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
| Game libraries | Anything under the folders of Steam, Epic, GOG, Xbox, Riot, Ubisoft, EA or Battle.net, and under the folders you add | Keyboard listener removed |
| Exclusive full screen | Any program in Direct3D exclusive full screen | The gesture is refused when you try it |

"Keyboard listener removed" means exactly that: while the game is in front, Enye receives no keys at all. It comes back
when you switch to another window.

## When a game is not detected

A game that Windows does not know, installed outside the usual libraries and running in a borderless window, looks like
any other program. Two ways to fix it, both in **Settings → Games and apps**:

- **Excluded applications → Pick from open apps**: with the game running, choose it from the list.
- **Other game folders**: add the folder where you keep your games.

To see how Enye would treat a program:

```powershell
enye.exe --check-game "D:\Games\MyGame\game.exe"
```

It prints `allow`, `excluded`, `windows-game` or `game-folder`.

## Anti-cheat

Enye does not read or write the memory of any program and only opens other processes to read the path of their
executable. Still, it is a program with a global keyboard listener, and each anti-cheat system decides on its own what
it tolerates. That is one more reason why Enye removes the listener in games. If a game is strict, add it to the
excluded applications or exit Enye while you play.
