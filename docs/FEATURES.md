# What this build adds

This is Smooth 0.6.0 from [fursonek/smooth](https://github.com/fursonek/smooth) with 50 changes of our own on the branch
`my-changes`. The [README](../README.md) describes the whole program, the original and ours together. This page lists only what
is ours: what it is, where to switch it on, and what to know about it. [DESIGN.md](DESIGN.md) says how each part works inside.

The pictures are drawn by the program itself with made-up data (`smooth --render`), so they show no real desktop.

- [Where to begin](#where-to-begin)
- [The bar](#the-bar)
- [The island and the bar at the top](#the-island-and-the-bar-at-the-top)
- [Start, search and the command palette](#start-search-and-the-command-palette)
- [Windows](#windows)
- [Home panel and quick settings](#home-panel-and-quick-settings)
- [Other programs in the island](#other-programs-in-the-island)
- [Fixes to the original](#fixes-to-the-original)
- [Keys](#keys)
- [What goes online](#what-goes-online)
- [Not tried on a real desktop yet](#not-tried-on-a-real-desktop-yet)
- [What it costs](#what-it-costs)
- [Keeping this build](#keeping-this-build)

## Where to begin

*Settings → General → Smooth is* says how much of the desktop Smooth takes:

| Choice | What it means |
|---|---|
| Just the bar | The bar and its pill. Start, Alt+Tab and the rest stay with Windows. |
| Everything | Start, the window switcher, the bar at the top with the island, minimised windows on the bar. |
| Your own mix | Four switches appear under the choice: Windows key, Alt+Tab, Bar at the top, Minimised windows. |

![Your own mix with its four switches](images/features/settings-mix.png)

The settings are short to begin with. *Advanced settings*, at the bottom of the list of pages, adds five pages for those who like
to tinker: *Bar at the top*, *Arrangement*, *Quick settings*, *Windows and switching* and *Other apps*. Nothing is hidden from
`config.toml` either way.

Where minimised windows wait on the bar, the settings are a window like those: **–** puts them on the bar, and so does a click
on another window or on the desktop; **×** closes them, and then they are not on the bar. Put away, they wait next to the
minimised windows for ten minutes: a click there, or on any button that opens the settings, brings them back on the page they
were on. After ten minutes, or after ×, they begin at *General* again. A click on the bar leaves them open, so islands can be
dragged while the settings say how.

Without minimised windows on the bar there is nowhere for them to wait: they stay open next to other windows until they are
closed, and still remember their page for ten minutes.

![The settings waiting on the bar beside two minimised windows](images/features/bar-settings.png)

## The bar

| Feature | What it does | Where |
|---|---|---|
| Folders of apps | Hold one app over another for a moment and let go: the two become one icon that opens to show what is in it. Drag an app out to take it out again. | on the bar itself |
| Folders of files | A folder stands next to the apps. A click opens what is in it, and anything can be dragged out into another program. | *Bar → Folders*, or drop a folder on the apps |
| Downloads | The Downloads folder, newest first. | *Bar → Folders* |
| Only from today | A folder on the bar shows only what came or was changed today; the rest is a click away in Explorer. Folders inside it show everything. | right-click the folder on the bar → *Only from today* |
| Recycle Bin | Drop files on it to throw them away; right-click to empty it (Windows asks first). | *Bar → Folders → Recycle Bin* |
| Minimised windows | They wait next to the folders, by name or as small pictures with the icon of their app in front. A click brings one back. | *Bar → Apps → Minimised windows* |
| Keep the last apps | Three apps that were closed stay at the end of the bar until others take their place. | *Bar → Apps → Keep the last apps* |
| Menu of an app | Begins with the files the app opened last, and can hide its windows or those of every other app. | right-click an app |
| Drop a file on an app | Opens the file with that app. Hold it there and the app's window comes forward. | drag a file onto an app |
| Hide islands | Every island except the apps can be hidden and comes back to the place it had. The pill can be dragged like the others. | *Bar → Islands*, or right-click an island |
| Over full-screen apps | Rest the pointer at the edge of the screen and the bar comes out over a film or another full-screen app. Never in games. | *Bar → Come out over full-screen apps* |
| Keyboard layout | With more than one layout, the status says which one the window in front writes with (`EN`). A click takes the next. | shows by itself; *Arrangement → Clock and status* switches it off |
| Seconds | The clock counts the seconds. | *General → Seconds in the clock* |
| Icons in one style | The apps get icons from a free set: Papirus, Tela, Fluent or Colloid. An app the set does not know keeps its own. | *Appearance → Icons of apps* |
| Order of things | Drag rows to order the islands and what the status shows, and switch each on or off. | *Arrangement* |

![The bar with a folder of apps and the music in the pill](images/features/folder-bar.png)

![The keyboard layout in the status, between the weather and the network](images/features/bar-keyboard.png)

## The island and the bar at the top

*Bar → Island at the top* takes the pill out of the bar and makes it part of the top edge of the screen, like the island of a
phone.

- It always shows the time, with one small thing beside it: the cover of what plays, a timer, the next event.
- Bring the pointer close and Home opens, one page at a time: music, calendar, timer, the lists. The icons at the bottom or the
  mouse wheel turn the pages.
- Drag files or text onto it and they wait there until they are dragged out again.
- It says small things in passing: charging, a low battery, a Bluetooth device that connected, Caps Lock, and the program that
  begins to use the camera or the microphone (*Notifications → Small things*).
- *Black island* makes it black like the edge of the screen. *Keep space for the island* makes maximised windows start below it.

*Bar at the top* turns that edge into a menu bar like a Mac's: the app in front on the left, tray and status on the right as plain
text, the island in the middle. The apps stay at the bottom as a dock.

![The bar at the top with the app in front, the open apps, the status and the clock](images/features/topbar-all.png)

The page *Bar at the top* of the advanced settings has the rest:

| Setting | What it does |
|---|---|
| Black bar | Black from side to side instead of glass. It casts no shadow on the window below. |
| Black island | In a black bar the island floats as a slightly lighter capsule, and is not there while it has nothing to show. |
| Clock in the bar | The clock stands at the end of the bar, and the island in the middle has none. |
| Date | Short, long or off. |
| Apps on the screen | The apps that have a window on the screen stand next to the app in front, as icons. A click brings one forward. |

![A black bar with the island floating in it](images/features/topbar-black-music.png)

Small islands (memory, processor, disks, network, limits, GitHub, screen time, scripts) can stand in the bar at the top instead of
the one at the bottom: *Arrangement → In the bar at the top*.

*Appearance → Liquid glass* makes the glass clearer and puts light on its edges.

## Start, search and the command palette

| Feature | What it does | Where |
|---|---|---|
| Start fills the screen | Every app as a large icon, like Launchpad on a Mac. Typing still searches. | *Start and search → Start fills the screen* |
| Only the pinned apps | With *Show all apps* off, Start shows the pinned apps alone, in a panel no larger than they need. Search still finds everything. | *Start and search → Show all apps* |
| Behind Start | While Start fills the screen, the rest of it can be *Blurred* (the windows out of focus and a little darker) or *Desktop only* (the wallpaper alone, as if every window had been minimised). No window is moved or minimised, so everything is as it was when Start closes. The bar and the island stay as they are. | *Start and search → Behind Start* (shown while *Start fills the screen* is on) |
| Start in the middle | Start that fills the screen stands in the middle of it, from side to side and from top to bottom, however many apps it shows and wherever its button is on the bar. | — |
| Folders in Start | Hold a pinned app over the middle of another for a moment and let go: the two become a folder, a tile with their small icons. A click opens it inside Start, where it can be given a name; Esc or the arrow leads back. Drag an app up out of the open folder, or right-click it, to take it out; right-click the folder to rename it or to take all apps out. These folders are Start's own, not those of the bar. | in Start itself |
| Arrange the pinned apps | Drag a pinned app or a folder past the middle of another tile: it takes that place and the ones between move up by one. Works in the small Start and in the one that fills the screen. | in Start itself |
| Forget what I copied | The list on Win+V lets go of what was copied more than an hour, a day, a week or a month ago. Pinned ones stay. *Never* keeps the last 150 texts and files and 60 pictures, as before. | *Privacy → Forget what I copied* |
| Search learns | What is opened often comes first. The list stays on this computer. | *Start and search → What I open often comes first* |
| Converting | `10 km in miles`, `72 f`, `5 fl oz in ml`. With *Convert money* on, `$20 in eur` too. | type it; *Start and search → Convert money* |
| A look at a file | Choose a file with the arrows and Space shows it large without opening it. | Space on a result |
| Short names | `np` for an app, `ub` for a profile of Terminal: typed in full it is the first answer. | Ctrl+K on a result; listed under *Start and search → Short names* |
| Command palette | The same search in the middle of the screen, with pages of its own: Terminal profiles, open windows, clipboard, Windows settings, power. | *Start and search → Command palette → Opens with* |
| Hibernate | With Lock, Sleep and the others, where the computer can. | power menu, search, the palette's Power page |

![Start with the pinned apps alone](images/features/start-wide-pins.png)

![The command palette](images/features/palette.png)

The key of the palette is **off until one is chosen**: Alt+Space or Win+Alt+Space. Alt+Space is otherwise the menu of a window,
and the Command Palette of PowerToys uses it too where that runs; once Smooth has the key, PowerToys' palette no longer opens on
it. Typing `command palette` into Start opens the palette without any key.

![The power menu with Hibernate](images/features/menu-power.png)

## Windows

| Feature | What it does | Where |
|---|---|---|
| Alt+Tab, behaviour | Minimised windows among the others, at the end or left out; only the windows of this screen; one window for each app; how soon the windows show. | *Windows and switching* |
| Alt+Tab, closing | The chosen window has a cross, the middle button closes any of them, a click beside them all means never mind. | in the switcher |
| Key above Tab | With Alt, goes through the windows of the app in front. | *Windows and switching → Key above Tab* |
| All windows | Every window side by side with no key to hold, like Mission Control. A click, a number or Enter goes to one, Delete closes one, typing narrows them down. | a screen corner, `all windows` in Start, or *All windows* in the menu of an app |
| Screen corners | A corner does something when the pointer is pushed into it: show the desktop, all windows, Task View, Start, or lock. *Sensitivity* sets how long the pointer has to stay. | *General → Screen corners* |
| Click the wallpaper | A click between the icons of the desktop puts every window aside; the next brings them back. While it is on, Smooth hears every click of the mouse and looks only at whether one landed on the wallpaper. | *General → Click the wallpaper to show the desktop* |
| Genie | A minimised window slips into its place on the bar. Brought back, it is simply there again: the flight back ended in a flash. | *Appearance → Genie when minimising* |
| No line around windows | Removes the thin line Windows 11 draws around each window. | *Windows and switching → No line around windows* |
| Corners | Round, small or square, with a list of programs to leave alone. | *Windows and switching → Corners* |

![All windows side by side](images/features/overview.png)

Programs that run as administrator keep their look, and when Smooth ends every window is as Windows made it. See-through windows
of other programs and a restyled Settings app need code inside those programs; Smooth does not go there, so that stays with
Windhawk.

## Home panel and quick settings

| Feature | What it does | Where |
|---|---|---|
| Music stays out of the pill | The music is in the panel only, and the pill keeps to the rest. | *Home panel → Music in the pill* |
| Words of the song | The line that is being sung stands under the title while it lasts. Off until switched on, because it asks lrclib.net. | *Home panel → Words of the song* |
| Quick buttons | Which buttons there are and in which order, by dragging. | *Quick settings → Buttons* |
| Buttons of your own | A button that opens a program, a file, a folder or an address. | *Quick settings → A button of your own* |
| Battery of AirPods | How full the left one, the right one and the case are: as rings that fill up in the pill when they connect, as a card in Home for as long as they are connected, in the list of Bluetooth devices, and a word in the pill when one is nearly empty. Beats with the same chip too. No driver and no other program. | *Privacy → Battery of AirPods* |
| Music follows the ear | Take one out and the music stops; put it back and it goes on. Music you stopped yourself stays stopped. | *Privacy → Pause when one is taken out* |

![The line that is being sung, in the player](images/features/home-lyrics.png)

![Quick settings with buttons of one's own in the last row](images/features/quick-own.png)

![The AirPods in Home: a ring each for the left one, the right one and the case](images/features/home-pods.png)

## Other programs in the island

Any program or script can say what it is doing, and the island shows it next to the clock:

```
smooth --activity id=render title=Rendering text="Scene 4 of 9" progress=42%
smooth --activity id=tea title=Tea countdown=180
smooth --activity id=render end
```

| Feature | What it does | Where |
|---|---|---|
| Activities | A title, how far it is, a countdown, from any program of the same user. | *Other apps → What other programs are doing* |
| Scripts | A command runs every minute, hidden, and its last line stands on the bar under a name. | *Other apps → Scripts* |
| Downloads | A file on its way into Downloads, and how much of it is there. | *Other apps → Downloads* |
| Join meetings | When the next event has a link to a meeting and begins within five minutes, a click on the island joins it. | *Other apps → Join meetings* |

The README has the full list of what `--activity` takes.

## Fixes to the original

Some are our own finds, some were reported to the original project.

- The pill keeps quiet about what is switched off: with the calendar or the music off in the home panel it went on showing the
  next event and the song.
- A time and a day that are written a little differently are read: "Dentist 3 p.m.", "Dentist @3pm", "Exam this Friday".
- A daily rule of a calendar counts only the days of the month it names.
- Sums typed in capital letters are calculated.
- The addresses of this computer and this network are offered to open (`localhost:3000`, `192.168.1.1`).
- A Steam game with quote marks in its name is read whole.
- A pasted address of a GitHub profile gives the name alone.
- *Clear everything* stays in view under the notifications.
- The screens are looked at again after they wake up.
- Reading the notifications no longer calls for reading them again.
- The icon chosen for an app is used wherever the app is shown.
- A window gets the button of the shortcut that is pinned for it.
- A window that stays on top is not taken for the one used last.
- The frame in Alt+Tab jumps, so that it does not pass behind the pictures.
- The arrows up and down in Alt+Tab and All windows go to the row above or below. They used to go to the window beside, or past the
  last one, and then no window had the frame.
- Alt+Tab is ours from the first press where another program keeps Alt to itself for a moment, as *Grab And Move* of PowerToys
  does. Windows' own switcher used to open first, and ours behind it at the second press.
- A key chosen for the command palette works at once. It used to wait for Smooth to be started again.
- Start that fills the screen is in the middle of it. It used to lean against the left edge when its button was left of the middle.
- A rare crash at the start is gone: a worker thread that ended at the wrong moment could take the compositor's ground away. It
  showed in the tests about one run in twenty.

## Keys

| Keys | |
|---|---|
| Alt+Space or Win+Alt+Space | the command palette, once chosen in the settings |
| Backspace in an empty field, or Escape | back a page in the palette |
| Ctrl+K, or a right click | everything else that can be done with a result |
| Ctrl+Enter | open an app or a Terminal profile as administrator |
| Space on a file in search | a large look at it; Space or Escape puts it away |
| Alt + the key above Tab | the windows of the app in front |
| Delete in Alt+Tab or All windows | close the chosen window |
| a number in Alt+Tab or All windows | go to that window |
| the arrows in Alt+Tab or All windows | move the frame, up and down by a row |

A copy started with `--try` takes no keys, so these work in the installed copy only.

## What goes online

Nothing new talks to the network until it is switched on. Three of our features do:

| Feature | What is sent | To |
|---|---|---|
| A set of icons | the names of the icons asked for, one by one | the set's repository on GitHub |
| Convert money | nothing about you or what you typed; the day's list of rates is fetched, at most twice a day | European Central Bank |
| Words of the song | the title and the artist of each song that plays | lrclib.net |

Scripts under *Other apps* are your own commands and run with your rights.

The battery of AirPods is heard, not asked for: they broadcast it over Bluetooth to whoever is near, and Smooth listens only while
a pair is connected. Nothing is sent, to them or anywhere else.

## Not tried on a real desktop yet

Everything has tests and was drawn in all 16 languages. These were not tried on a running copy, because trying them would have
changed something on the desktop of the person using it, or needs hardware or a yes that was not there:

- a click on the keyboard layout, and whether the status follows a change of layout;
- the words of a song with real music (a real answer of the service for a known song is read correctly);
- Hibernate itself;
- no line around windows and the corners of windows;
- the progress of a download, and joining a meeting;
- fetching a set of icons;
- dropping a file on an app, *Hide the others*;
- a corner that shows all windows, and the click on the wallpaper;
- moving a small island into the bar at the top;
- music that stops when an AirPod is taken out and goes on when it is back (a real pair near by was heard and read rightly, ears included; the music was not watched).

## What it costs

| Build | Program file | Against the original |
|---|---|---|
| Original 0.6.0 | 4,145,664 bytes | |
| This build (`6027abc`) | 5,329,920 bytes | +28.6 % |

It is still one file with nothing beside it. Nothing of ours runs while nothing happens, with three exceptions, each off
until it is switched on: a clock with seconds wakes the program once a second, the click on the wallpaper listens to the mouse, and
a script of your own runs every minute.
The README's *What it costs* has the times and the memory.

## Keeping this build

The installed copy is this build, not the official one. **Do not press *Update now*** in the pill: it would bring the official
version, without anything on this page. To take a new official version in:

```
git fetch upstream
git merge upstream/main
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
cargo build -p smooth-shell --release
.\target\release\smooth.exe --install
```

To try a build next to the installed one without touching it:

```
$env:SMOOTH_HOME = "$PWD\target\try-home"
$env:SMOOTH_LIFT = '70'
cargo build -p smooth-shell --profile fast
.\target\fast\smooth.exe --try
```

`SMOOTH_HOME` gives the copy its own settings, `SMOOTH_LIFT` keeps its bar off the bar of the installed one, and `SMOOTH_KEYS=1`
lets it take the keys its settings name, to try the palette's key. `smooth --render <view> out.png` draws one view with made-up
data; the views are listed in `pick` in `crates/shell/src/render.rs`.

Nothing of this branch is pushed anywhere unless you push it.
