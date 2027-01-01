# Game mode

> En español: [Modo juego](Modo-juego)

In a game, a letter plus Space is usually "move and jump", not "type an accent". With **Do not activate in games**
turned on, Enye steps aside while a game is in front.

## How Enye knows

Each time the foreground window changes, Enye looks at the program that owns it:

| Signal | What counts | Effect |
| --- | --- | --- |
| Excluded applications | A program whose file name contains one of your entries | Keyboard listener removed. Works even with game mode off |
| Games Windows recognizes | Programs in the Windows list of games (Xbox Game Bar) | Keyboard listener removed |
| Game libraries | Anything under the library folders of Steam, Epic, GOG, Xbox, Riot, Ubisoft or EA, and under the folders you add | Keyboard listener removed |
| Exclusive full screen | Any program in Direct3D exclusive full screen | The listener stays, but the bar does not open |

"Keyboard listener removed" means exactly that: while the game is in front, Enye receives no keys at all. It comes back
when you switch to another window.

## When a game is not detected

A game that Windows does not know, installed outside the usual libraries and running in a borderless window, looks like
any other program. Battle.net games are the usual case: they are installed straight into `Program Files`, not into a
library folder. Two ways to fix it, both in **Settings → Games and apps**:

- **Excluded applications → Pick from open apps**: with the game running, choose it from the list.
- **Other game folders**: add the folder where you keep your games.

To see how Enye would treat a program:

```powershell
.\enye.exe --check-game "D:\Games\MyGame\game.exe" | Out-Host
```

It prints `allow`, `excluded`, `windows-game` or `game-folder`. (`| Out-Host` makes PowerShell wait for the answer:
Enye is a windowed program, and a terminal does not wait for those.)

The opposite can also happen: a program that lives in a library folder and is not a game, such as a tool installed
next to your games, is treated as one and gets no accents. The Epic Games launcher and the Unreal editor are already
left out.

## Anti-cheat

Enye does not read or write the memory of any program and only opens other processes to read the path of their
executable. Still, it is a program with a global keyboard listener, and each anti-cheat system decides on its own what
it tolerates. That is one more reason why Enye removes the listener in games. If a game is strict, add it to the
excluded applications or exit Enye while you play.
