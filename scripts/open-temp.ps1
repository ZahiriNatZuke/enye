param([string]$Exe,[string]$Out)
Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition 'using System;using System.Runtime.InteropServices;public static class O{[StructLayout(LayoutKind.Sequential)]public struct R{public int l,t,r,b;}[DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern IntPtr FindWindowW(string c,string t);public static IntPtr Find(){return FindWindowW("Tauri Window",null);}[DllImport("user32.dll")]public static extern bool IsWindowVisible(IntPtr h);[DllImport("user32.dll")]public static extern bool GetWindowRect(IntPtr h,out R r);}'
$env:ENYE_CONFIG_DIR=Join-Path ([IO.Path]::GetTempPath()) 'enye-open'; [void](mkdir $env:ENYE_CONFIG_DIR,$Out -Force)
foreach($round in 1,2){
 $p=Start-Process $Exe -PassThru; $c=[Diagnostics.Stopwatch]::StartNew()
 while($c.ElapsedMilliseconds -lt 15000){$h=[O]::Find();if($h -ne [IntPtr]::Zero -and [O]::IsWindowVisible($h)){break};Start-Sleep -Milliseconds 2}
 "round $round visible after $($c.ElapsedMilliseconds) ms"; $r=New-Object O+R;[void][O]::GetWindowRect($h,[ref]$r);$c.Restart();$shots=@()
 foreach($i in 1..14){$b=New-Object Drawing.Bitmap 460,340;$g=[Drawing.Graphics]::FromImage($b);$full=New-Object Drawing.Bitmap ($r.r-$r.l),($r.b-$r.t);[Drawing.Graphics]::FromImage($full).CopyFromScreen($r.l,$r.t,0,0,$full.Size);$g.DrawImage($full,0,0,460,340);$shots+=,@($c.ElapsedMilliseconds,$b);Start-Sleep -Milliseconds 15}
 $sheet=New-Object Drawing.Bitmap 1840,1360;$g=[Drawing.Graphics]::FromImage($sheet);$n=0;foreach($s in $shots){$x=460*($n%4);$y=340*[Math]::Floor($n/4);$g.DrawImage($s[1],$x,$y);$g.DrawString("$($s[0]) ms",(New-Object Drawing.Font 'Arial',16),[Drawing.Brushes]::Red,$x+300,$y+300);$n++}
 $sheet.Save("$Out\open-$round.png");Stop-Process -Id $p.Id;Start-Sleep 1 }
