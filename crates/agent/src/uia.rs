//! The caret through UI Automation, the newer accessibility of Windows. File Explorer, the search
//! of the taskbar and programs made with Qt (Telegram) tell their caret only here.
//!
//! Used from the second thread of `caret` and never in a restricted Enye. It asks for positions
//! only: no call here reads text.

use std::ffi::c_void;
use std::ptr::null_mut;

use enye_core::place::Rect;
use enye_core::sys::wide;

use crate::bar;
use crate::caret::{Guid, Variant, LOAD_LIBRARY_SEARCH_SYSTEM32};
use crate::win::*;

const CLSID_AUTOMATION: Guid = Guid(0xE22A_D333, 0xB25F, 0x460C, [0x83, 0xD0, 0x05, 0x81, 0x10, 0x73, 0x95, 0xC9]);
const IID_AUTOMATION_2: Guid = Guid(0x3472_3AFF, 0x0C9D, 0x49D0, [0x98, 0x96, 0x7A, 0xB5, 0x2D, 0xF8, 0xCD, 0x8A]);
const IID_TEXT: Guid = Guid(0x32EB_A289, 0x3583, 0x42C9, [0x9C, 0x59, 0x3B, 0x6D, 0x9A, 0x1E, 0x9B, 0x6A]);
const IID_TEXT_2: Guid = Guid(0x506A_921A, 0xFCC9, 0x409F, [0xB2, 0x3B, 0x37, 0xEB, 0x74, 0x10, 0x68, 0x72]);
const TEXT_PATTERN: i32 = 10014;
const TEXT_PATTERN_2: i32 = 10024;
const EDIT: i32 = 50004;
const COMBO_BOX: i32 = 50003;
const CLSCTX_INPROC_SERVER: u32 = 1;
/// How long a program may take to answer before it is given up. Windows would wait 20 seconds, and
/// the gestures made meanwhile would not find their caret.
const TIMEOUT_MS: u32 = 1000;

/// Places of the methods in the tables of `UIAutomationClient.h`.
mod slot {
    pub const RELEASE: usize = 2;
    pub const AUTOMATION_FROM_WINDOW: usize = 6;
    pub const AUTOMATION_FOCUSED: usize = 8;
    pub const AUTOMATION_PROPERTY_IS: usize = 23;
    pub const AUTOMATION_SET_CONNECTION_TIMEOUT: usize = 61;
    pub const AUTOMATION_SET_TRANSACTION_TIMEOUT: usize = 63;
    pub const ELEMENT_FIND_FIRST: usize = 5;
    pub const ELEMENT_PATTERN: usize = 14;
    pub const ELEMENT_CONTROL_TYPE: usize = 21;
    pub const ELEMENT_RECTANGLE: usize = 43;
    pub const TEXT_SELECTION: usize = 5;
    pub const TEXT_CARET: usize = 10;
    pub const RANGES_GET: usize = 4;
    pub const RANGE_CLONE: usize = 3;
    pub const RANGE_EXPAND: usize = 6;
    pub const RANGE_RECTANGLES: usize = 10;
    pub const RANGE_MOVE_END: usize = 14;
}

type CoCreateInstance = unsafe extern "system" fn(*const Guid, *mut c_void, u32, *const Guid, *mut *mut c_void) -> i32;
type GetObject = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
type GetUpperBound = unsafe extern "system" fn(*mut c_void, u32, *mut i32) -> i32;
type GetItem = unsafe extern "system" fn(*mut c_void, *const i32, *mut c_void) -> i32;
type DestroyArray = unsafe extern "system" fn(*mut c_void) -> i32;

/// An owned COM object: released when dropped.
struct Object(*mut c_void);

impl Object {
    /// Calls `fill` with the place for a new object, and takes the object if it gave one.
    fn from(fill: impl FnOnce(*mut *mut c_void) -> i32) -> Option<Object> {
        let mut object = null_mut();
        let status = fill(&mut object);
        // Made only when there is one: an empty `Object` would be released too.
        let object = (!object.is_null()).then(|| Object(object))?;
        (status >= 0).then_some(object)
    }

    /// The method at `slot` of the table of this object.
    ///
    /// # Safety
    /// `F` must be the signature of that method, and `slot` inside the table of this interface.
    unsafe fn method<F: Copy>(&self, slot: usize) -> F {
        const { assert!(std::mem::size_of::<F>() == std::mem::size_of::<*const c_void>()) };
        // SAFETY: a COM object starts with a pointer to its table of methods; the rest is the caller's word.
        unsafe { std::mem::transmute_copy(&*(*self.0.cast::<*const *const c_void>()).add(slot)) }
    }
}

impl Drop for Object {
    fn drop(&mut self) {
        // SAFETY: this is the only owner, so it is released exactly once.
        unsafe { self.method::<unsafe extern "system" fn(*mut c_void) -> u32>(slot::RELEASE)(self.0) };
    }
}

pub struct Automation {
    root: Object,
    upper_bound: GetUpperBound,
    item: GetItem,
    destroy: DestroyArray,
}

impl Automation {
    /// To be called on a thread where COM is started. `None` where Windows does not offer it.
    pub fn new() -> Option<Automation> {
        // SAFETY: documented functions of two system libraries, loaded from System32 only, with
        // their documented signatures; the timeouts are methods of the interface asked for.
        unsafe {
            let ole = LoadLibraryExW(wide("ole32.dll").as_ptr(), 0, LOAD_LIBRARY_SEARCH_SYSTEM32);
            let arrays = LoadLibraryExW(wide("oleaut32.dll").as_ptr(), 0, LOAD_LIBRARY_SEARCH_SYSTEM32);
            if ole == 0 || arrays == 0 {
                return None;
            }
            let find = |library: HANDLE, name: &std::ffi::CStr| {
                let found = GetProcAddress(library, name.as_ptr().cast());
                (!found.is_null()).then_some(found)
            };
            let create: CoCreateInstance = std::mem::transmute(find(ole, c"CoCreateInstance")?);
            let upper_bound: GetUpperBound = std::mem::transmute(find(arrays, c"SafeArrayGetUBound")?);
            let item: GetItem = std::mem::transmute(find(arrays, c"SafeArrayGetElement")?);
            let destroy: DestroyArray = std::mem::transmute(find(arrays, c"SafeArrayDestroy")?);
            let root = Object::from(|out| create(&CLSID_AUTOMATION, null_mut(), CLSCTX_INPROC_SERVER, &IID_AUTOMATION_2, out))?;
            for slot in [slot::AUTOMATION_SET_CONNECTION_TIMEOUT, slot::AUTOMATION_SET_TRANSACTION_TIMEOUT] {
                root.method::<unsafe extern "system" fn(*mut c_void, u32) -> i32>(slot)(root.0, TIMEOUT_MS);
            }
            Some(Automation {
                root,
                upper_bound,
                item,
                destroy,
            })
        }
    }

    /// The caret of the element with the keyboard or, if it does not tell, the place of its text field.
    pub fn caret(&self) -> Option<Rect> {
        // SAFETY: method of `IUIAutomation`.
        let element = Object::from(|out| unsafe { self.root.method::<GetObject>(slot::AUTOMATION_FOCUSED)(self.root.0, out) })?;
        self.caret_at(&element)
    }

    /// As `caret`, for the element with the keyboard inside `window`, which Windows does not know to
    /// have it: the page of a browser kept in a window apart.
    pub fn caret_in(&self, window: HWND) -> Option<Rect> {
        type FromWindow = unsafe extern "system" fn(*mut c_void, HWND, *mut *mut c_void) -> i32;
        type PropertyIs = unsafe extern "system" fn(*mut c_void, i32, Variant, *mut *mut c_void) -> i32;
        type FindFirst = unsafe extern "system" fn(*mut c_void, i32, *mut c_void, *mut *mut c_void) -> i32;
        const HAS_KEYBOARD_FOCUS: i32 = 30008;
        const DESCENDANTS: i32 = 4;
        // SAFETY: methods of `IUIAutomation` and `IUIAutomationElement`.
        let element = unsafe {
            let page = Object::from(|out| self.root.method::<FromWindow>(slot::AUTOMATION_FROM_WINDOW)(self.root.0, window, out))?;
            let focused = Object::from(|out| {
                self.root.method::<PropertyIs>(slot::AUTOMATION_PROPERTY_IS)(self.root.0, HAS_KEYBOARD_FOCUS, Variant::yes(), out)
            })?;
            Object::from(|out| page.method::<FindFirst>(slot::ELEMENT_FIND_FIRST)(page.0, DESCENDANTS, focused.0, out))?
        };
        self.caret_at(&element)
    }

    fn caret_at(&self, element: &Object) -> Option<Rect> {
        let caret = caret_range(element).and_then(|range| self.caret_of(&range));
        caret.filter(|caret| bar::believable(*caret)).or_else(|| field(element))
    }

    /// Where a range is. An empty one often has no rectangle: then the character before it says
    /// where it is (there is one: the letter of the gesture was just typed), or the one after it.
    fn caret_of(&self, range: &Object) -> Option<Rect> {
        type MoveEnd = unsafe extern "system" fn(*mut c_void, i32, i32, i32, *mut i32) -> i32;
        type Expand = unsafe extern "system" fn(*mut c_void, i32) -> i32;
        const START: i32 = 0;
        const CHARACTER: i32 = 0;
        if let Some(own) = self.last_rectangle(range) {
            return Some(right_end(own));
        }
        // SAFETY: methods of `IUIAutomationTextRange`, on copies of the range.
        unsafe {
            let before = Object::from(|out| range.method::<GetObject>(slot::RANGE_CLONE)(range.0, out))?;
            let mut moved = 0;
            let status = before.method::<MoveEnd>(slot::RANGE_MOVE_END)(before.0, START, CHARACTER, -1, &mut moved);
            if status >= 0 && moved == -1 {
                if let Some(character) = self.last_rectangle(&before) {
                    return Some(right_end(character));
                }
            }
            let after = Object::from(|out| range.method::<GetObject>(slot::RANGE_CLONE)(range.0, out))?;
            if after.method::<Expand>(slot::RANGE_EXPAND)(after.0, CHARACTER) < 0 {
                return None;
            }
            self.last_rectangle(&after).map(|character| Rect {
                right: character.left.saturating_add(1),
                ..character
            })
        }
    }

    /// The last rectangle of a range: the one of its last line.
    fn last_rectangle(&self, range: &Object) -> Option<Rect> {
        // SAFETY: the array of doubles is ours to destroy, and only items inside its bounds are read.
        unsafe {
            let mut array = null_mut();
            let status = range.method::<GetObject>(slot::RANGE_RECTANGLES)(range.0, &mut array);
            if array.is_null() {
                return None;
            }
            let mut last = -1;
            let mut sides = [0f64; 4];
            let mut read = status >= 0 && (self.upper_bound)(array, 1, &mut last) >= 0 && last >= 3;
            for (index, side) in (last.saturating_sub(3)..).zip(sides.iter_mut()) {
                read = read && (self.item)(array, &index, (side as *mut f64).cast()) >= 0;
            }
            (self.destroy)(array);
            let [left, top, width, height] = sides;
            (read && height >= 1.0).then_some(Rect {
                left: left as i32,
                top: top as i32,
                right: (left + width) as i32,
                bottom: (top + height) as i32,
            })
        }
    }
}

/// The caret at the right end of a rectangle; a narrow one is the caret itself.
fn right_end(rect: Rect) -> Rect {
    if rect.width() <= 2 {
        return rect;
    }
    Rect {
        left: rect.right - 1,
        ..rect
    }
}

/// The range of the caret, or the selection where the program does not tell the caret apart.
fn caret_range(element: &Object) -> Option<Object> {
    type GetPattern = unsafe extern "system" fn(*mut c_void, i32, *const Guid, *mut *mut c_void) -> i32;
    type GetCaret = unsafe extern "system" fn(*mut c_void, *mut i32, *mut *mut c_void) -> i32;
    type GetRange = unsafe extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> i32;
    let pattern = |id: i32, kind: &Guid| {
        // SAFETY: method of `IUIAutomationElement`.
        Object::from(|out| unsafe { element.method::<GetPattern>(slot::ELEMENT_PATTERN)(element.0, id, kind, out) })
    };
    let caret = pattern(TEXT_PATTERN_2, &IID_TEXT_2).and_then(|text| {
        let mut active = 0;
        // SAFETY: method of `IUIAutomationTextPattern2`.
        Object::from(|out| unsafe { text.method::<GetCaret>(slot::TEXT_CARET)(text.0, &mut active, out) })
    });
    caret.or_else(|| {
        let text = pattern(TEXT_PATTERN, &IID_TEXT)?;
        // SAFETY: methods of `IUIAutomationTextPattern` and `IUIAutomationTextRangeArray`; an empty
        // array answers with an error.
        unsafe {
            let ranges = Object::from(|out| text.method::<GetObject>(slot::TEXT_SELECTION)(text.0, out))?;
            Object::from(|out| ranges.method::<GetRange>(slot::RANGES_GET)(ranges.0, 0, out))
        }
    })
}

/// What stands for the caret in a text field that does not tell it.
fn field(element: &Object) -> Option<Rect> {
    let mut kind = 0;
    let mut rect = RECT::default();
    // SAFETY: two methods of `IUIAutomationElement` that fill a number and a rectangle of ours.
    let read = unsafe {
        element.method::<unsafe extern "system" fn(*mut c_void, *mut i32) -> i32>(slot::ELEMENT_CONTROL_TYPE)(element.0, &mut kind) >= 0
            && element.method::<unsafe extern "system" fn(*mut c_void, *mut RECT) -> i32>(slot::ELEMENT_RECTANGLE)(element.0, &mut rect)
                >= 0
    };
    if !read || !matches!(kind, EDIT | COMBO_BOX) {
        return None;
    }
    bar::field_as_caret(Rect {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_without_an_answer_releases_nothing() {
        assert!(Object::from(|_| 0).is_none(), "no object and no error");
        assert!(Object::from(|_| -1).is_none(), "an error");
    }
}
