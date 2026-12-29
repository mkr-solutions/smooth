<p align="center"><img src="docs/images/banner.webp" width="100%" alt="The bar over three wallpapers: its glass takes their colours while the pill shows music, a message and the volume"></p>
<h1 align="center">Smooth</h1>
<p align="center">A shell for Windows 11: a floating bar of glass islands, and one pill that grows into whatever you need.</p>
<p align="center"><a href="https://github.com/fursonek/smooth/releases/latest">Download</a> · <a href="https://discord.gg/ypYdthMUR6">Discord</a> · <a href="CHANGELOG.md">What is new</a></p>

![Dark theme: quick settings, home panel and Start above the bar](docs/images/dark.jpg)

Smooth takes the place of the taskbar, the Start menu, Alt+Tab and the quick settings. It is one native program
written in Rust, drawn by the compositor that Windows itself uses. No browser engine, no background service, no account.

> **State: 0.6, early.** It runs, and it is careful with your taskbar, but it is young, so expect
> rough edges. `smooth --try` starts it next to the normal taskbar and changes nothing.

<p align="center"><a href="https://discord.gg/ypYdthMUR6"><img src="docs/images/discord.webp" width="100%" alt="Join us on Discord: get help, show your desktop, talk to the people who build it"></a></p>

## What it does

**The bar** has one island per thing: apps, date and weather, memory, processor, disks, network, AI plan limits, GitHub
activity, screen time, wallpaper. Where there is more than one keyboard layout, the status says which one the window in front
writes with, and a click takes the next. Drag islands, the pill and apps to reorder them, and right-click an island to hide it. Hold one app
over another for a moment and let go: the two become a folder, one icon that opens to show what is in it. Icons grow under the pointer, windows show live
previews that can be dragged to where the window should go, a program that wants you turns amber. It appears on every
screen, at the bottom or at the top, and always in the middle, whatever is on it. It can hide by itself, always or only
while a window reaches it: touch the edge of the screen and it comes out from under the pointer, spreading to both
sides.

Hover over a player on the bar to play, pause or skip tracks from its window preview. Smooth shows the controls the
player offers to Windows when it can match the app to a single media session. Turn off *Settings → Home panel → Music*
to hide these controls.

**It answers to the touch.** Icons give way when pressed and hop when they open something, until its window is there. Buttons
light up from the point of the click, islands rise to meet the pointer. There is a calm style without the bounces, and
three speeds.

**The pill** in the middle shows what matters now: the music with a live sound wave, a running timer, the next event, a
notification, a volume change, a microphone or camera in use and the program that began to use it, a login code to copy. With *Settings → Home panel → Music in the
pill* off, the music stays in the panel and the pill keeps to the rest. Click it and it becomes the home panel:

- player with seeking and, if you switch it on, the line of the song that is being sung; timer and focus mode;
- stash: the last things you copied, and files you dropped on the pill, ready to be dragged out again into any program;
- to-do list, notifications, calendar. “Dentist at 3 pm tomorrow” is enough to add an event.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files, and pictures you can actually see.
Type to search, arrows to choose, and <kbd>Enter</kbd> puts it right where you were typing. What you use often can be kept for good.

**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder, or point at it for a
closer look and draw on it. If you do nothing, it goes away by itself, and is in the list if you need it later.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

**Start and search** open with the Windows key: apps, Steam games, settings, files, sums, a few words with a meaning
of their own (`timer 10`, `yt lo-fi`, `gh rust`), and the web. A right click on an app pins it, runs it as administrator, shows where
its file is, or uninstalls it. *Settings → Search → Start fills the screen* makes Start a grid of every app in large icons, like
Launchpad on a Mac; typing still searches. With *Show all apps* off it is the pinned ones alone, and only as large as they need.
It stands in the middle of the screen either way, from side to side and from top to bottom, and the pinned apps can be dragged into another order. Hold one of them over
the middle of another for a moment and let go, and the two are a folder there: a tile that opens inside Start, with a name you can
give it. Drag an app up out of the open folder, or right-click it, to take it out again. *Settings → Start and search → Behind
Start* blurs the windows behind it, or shows the wallpaper alone as if they had all been put away; none of them is touched.

Search learns: what you open often comes first, from a list that stays on your computer (*Settings → Search → What I open often
comes first*). `10 km in miles`, `72 f` or `5 fl oz in ml` converts, and with *Convert money* switched on `$20 in eur` does too, with
the rates of the day from the European Central Bank. Choose a file with the arrows and <kbd>Space</kbd> shows it large without
opening it, like Quick Look on a Mac; Space or Escape puts it away.

**The command palette** is the same search in the middle of the screen, on Alt+Space or Win+Alt+Space (*Settings → Search → Command
palette*; off until you choose one, and typing `command palette` into Start opens it too). A result can open a page of its own:
Terminal asks which of its profiles to open, and there are pages for the open windows, what was copied, the settings of Windows and
turning the computer off (Hibernate is among them where the computer can). Backspace in an empty field or Escape goes back a page, Ctrl+K or a right click lists everything else that
can be done with a result, and Ctrl+Enter opens an app or a profile as administrator. Alt+Space is otherwise the menu of a window, and
Win+Alt+Space belongs to the Command Palette of PowerToys where that runs, so the key is yours to choose. That list also gives a
result a short name of your own, `np` for an app or `ub` for a profile of Terminal: typed in full it is the first answer, in Start
too, and *Settings → Search* lists the names you gave.

*Settings → Appearance → Genie when minimising* lets a minimised window slip into its place on the bar the way it does on a Mac. Brought back, it is simply there again.

**Alt+Tab** shows live windows, the one used last first. A quick press only switches and shows nothing. Type to filter, press a number to
jump, the arrows to move the frame (up and down by a row), Delete to close, and with Alt the key above Tab goes through the windows of the app in front. The window that is chosen has a
cross to close it, the middle button closes any of them, and a click beside them all means never mind. A window that stays on top of the
others, like a film in a corner, counts as used when it was used, not always. Under *Settings → Windows and switching*:
whether minimised windows are among them, at the end or left out, only the windows of this screen, one window for each app, and how soon the
windows show.

**All windows** side by side, larger and with no key to hold, like Mission Control on a Mac: push the pointer into a corner of the
screen that is set to it, type `all windows` into Start, or choose *All windows* in the menu of an app for the windows of that app
alone. A click, a number or Enter goes to a window, Delete closes one, typing narrows them down, and Escape or a click beside them
leaves everything as it was.

**AI plan limits** of all your accounts are one small mark on the bar, a ring for each that empties as the plan is used,
quiet until little is left. A click shows how much of every limit is left, when it starts over, and whether it will last at
this pace. The numbers come from what other programs keep on your computer: [T3 Code](https://github.com/pingdotgg/t3code)
(every account you use in it), the Claude app, Claude Code, Codex, or [any file or address of your own](#limits-from-anywhere).

**Agents.** If you let several of them work in T3 Code, the pill can tell you when one is done, has a question or needs your
permission, and a click opens that thread. Off until you switch it on under *Notifications*.

**Quick settings** hold Wi-Fi, Bluetooth (with how full each AirPod and the case are; the music stops when one is taken out), sound output, a volume for every app, brightness (external monitors too), power
mode, colour picker, night light, and the icons other programs keep in the notification area.

![Light theme: weather, home panel and Start](docs/images/light.jpg)

Colours follow the wallpaper. There is a dark and a light theme, keyboard control everywhere, names and values for screen readers,
and no movement when Windows is told to show no animations.

**Languages:** English, Čeština, Deutsch, Español, Français, Italiano, Magyar, Polski, Português, Tiếng Việt, Türkçe, Русский, 日本語,
简体中文, 繁體中文 and 한국어. Smooth follows the display language of Windows, or the one you choose under *Settings → General*. A better word
or another language is [a small change](CONTRIBUTING.md#languages).

| Keys | |
|---|---|
| <kbd>Win</kbd> or <kbd>Ctrl</kbd>+<kbd>Esc</kbd> | Start and search |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window. A folder counts as one and opens |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>N</kbd> | notifications in the home panel |
| <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>V</kbd> | volume of each app, and where the sound goes |
| <kbd>Win</kbd>+<kbd>B</kbd> | focus the first notification-area icon in quick settings. Use the arrows to choose one and <kbd>Shift</kbd>+<kbd>F10</kbd> or the Menu key to open its menu |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it, <kbd>Ctrl</kbd>+<kbd>Tab</kbd> shows only pictures, texts or files |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| drag an app onto another one, or onto a folder | puts them in a folder. Drag an app out of the open folder to take it out again; right-click the folder to rename it or to take all apps out |
| middle click on an app | new window by default. Turn on *Settings → Bar → Apps → Middle-click to close an app* to close all its windows instead |
| drag a file onto an app | opens it with that app. Hold it there for a moment and the app's window comes forward, to drop it into |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| right click | menu; <kbd>Shift</kbd>+right click on a notification-area icon to pin it, unpin it or end its program |

Each of these can be handed back to Windows in the settings.

The menu of an app on the bar begins with the files it opened last, where Windows keeps such a list (*Show recently opened items*
in the settings of Windows), and can hide its windows or those of every other app. *Settings → Bar → Apps → Keep the last apps*
leaves three apps that were closed at the end of the bar, until others take their place.

Turn on *Settings → Bar → Floating panels* to open Start, search, quick settings and other panels above the bar without moving its icons.
If the bar is at the top, panels open below it. Turn the switch off to let the islands expand again.

Every island except the apps can be hidden under *Settings → Bar → Islands*, and comes back to the place it had. A hidden pill still
comes out for notifications, codes, screenshots and the volume. The settings stay open until you close them, so you can try things out meanwhile. Where minimised windows wait on the bar
(*Settings → Bar → Apps → Minimised windows*), the settings can wait there too: their – button, or going on with another window,
puts them there, and × closes them for good.
For ten minutes after that they wait on the bar next to the minimised windows and open on the page they were on.

*Settings → Bar → Island at the top* takes the pill out of the bar and makes it part of the top edge of the screen, in the middle. There it
always shows the time, with one small thing beside it: the cover of what is playing, a timer, the next event. Notifications, the volume and
codes come out larger. Bring the pointer close and Home opens, one page at a time: music, calendar, timer, the lists. The icons at the
bottom or the mouse wheel turn the pages. Drag files or text onto it and they wait there until you drag them out again, also when the
stash is switched off in Home. The pill also says small things in passing: charging, a low battery, a
Bluetooth device that connected, Caps Lock. *Black island* makes it black like the edge of the screen instead of glass, and *Keep space for the island*
makes maximised windows start below it, so it never covers their tabs and buttons. *Bar at the top* turns that edge into a menu bar like a Mac's:
one strip of glass with the app in front on the left, tray and status on the right as plain text, the island in its middle, and the apps staying at the bottom as a dock. It stays when the bar hides. In a full-screen app it leaves with the bar and comes back with it.

*Settings → General → Screen corners* lets a corner of the screen do something when you push the pointer into it: show the desktop, show
all windows, open the Task View of Windows, open Start, or lock. *Sensitivity* sets how long the pointer has to stay there. *Click the
wallpaper to show the desktop*, below them, puts every window aside when you click between the icons of the desktop and brings them
back with the next click, as on a Mac. It is off until you want it: while it is on, Smooth hears every click of the mouse, and looks
at nothing but whether one landed on the wallpaper.

*Settings → Appearance → Liquid glass* makes the glass clearer and puts light on its edges.

Over a film or another full-screen app, rest the pointer at the edge of the screen for a moment and the bar comes out. Games keep the
edge to themselves. *Settings → Bar → Come out over full-screen apps* turns this off.

**Folders** can stand on the bar next to the apps. Drop one on the apps, or choose it under *Settings → Bar → Folders*. A click opens what is
in it: files open, folders open in place, and anything can be dragged from there into another program. Right-click the folder to see the newest
first (Downloads begins that way), to give it an icon of its own, or to take it off the bar. Drag folders to arrange them, and out of their
island to move all of them along the bar. *Downloads* is one click away there, minimised windows can wait
there by name, the icon of their app and a short title, or as small pictures of themselves (*Settings → Bar → Minimised windows*), and the **Recycle Bin** can stand at the end: drop files on it to
throw them away, right-click it to empty it (Windows asks first).

To show the bar on the main monitor alone, turn off *Settings → Bar → On every screen*. With a bar on every screen, *Open apps* below it chooses
whether each shows all open apps or only those with a window on that screen.

Turn on *Settings → Bar → Islands → Show desktop* for a button in the corner that works like <kbd>Win</kbd>+<kbd>D</kbd>.
Click it to show the desktop and click again to bring your windows back. Drag it along the bar to move it.

To keep a notification-area icon on the bar, open quick settings and choose *Pin icons* beside *In the background*.
You can also use *Settings → Bar → Tray icons*. Pinned icons appear together while their apps are running.
Drag the group to move it. When space runs out, select the count to see the rest in quick settings.

## Making it yours

*Settings → General → Smooth is* says how much of the desktop it takes: just the bar, or everything (Start, the window switcher, the bar at the
top with the island), or your own mix, which lists those pieces to switch one by one. The settings are short to begin with. *Advanced settings*, at the bottom of their list, adds the pages for
those who like to tinker:

- **Bar at the top**: black from edge to edge or glass, the clock at its end instead of in the island, the date short, long or not at all,
  and the apps that are on the screen next to the one in front. A black island in a black bar floats in it, a little lighter and round
  at both ends, and is not there while it has nothing to show.
- **Arrangement**: drag the rows to order the islands and switch each on or off; small islands (memory, processor, disks, network, limits,
  GitHub, screen time, scripts) can stand in the bar at the top instead; what the status shows, and in which order; the battery in numbers.
- **Quick settings**: which buttons there are, in which order, and buttons of your own that open a program, a file, a folder or an address.
- **Windows and switching**: how Alt+Tab behaves, no line around the windows of other programs, and their corners round, small or square,
  with a list of programs to leave alone. Programs that run as administrator keep their look, and when Smooth ends every window is as Windows made it.
- **Other apps**: see below.
- *Appearance → Icons of apps* gives the apps on the bar icons in one style from a free set: Papirus, Tela, Fluent or Colloid. The sets are
  not part of Smooth. The icon of each app is fetched from the set's repository on GitHub once and kept; an app the set does not know keeps its own.

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When Smooth quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts Smooth again, unless it had been running for less than a minute.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails: `smooth --restore`.

## Getting it

Download `smooth.exe` from the [latest release](https://github.com/fursonek/smooth/releases/latest). It is one file:

```
smooth.exe --try        beside the Windows taskbar, no keys taken
smooth.exe              the real thing
smooth.exe --install    copies it to your programs, with a shortcut
```

The file is not signed, so Windows may warn about it the first time. To build it yourself, get [Rust](https://rustup.rs) and the
Visual Studio C++ build tools, and run `cargo build --release`; the program is then in `target\release`.

`--quit` ends it, and `--uninstall` (or *Installed apps* in Windows) removes it, with everything it added elsewhere. Settings, to-dos and the rest live in
`%LOCALAPPDATA%\Smooth`; `config.toml` can be edited by hand. They are only deleted if you say so.

Needs Windows 11 on x64. So far it has run on one build of Windows, 26300.

**Updates** come from inside. When there is a new version, the pill says so; a click shows what is new, and *Update now* brings
it. Smooth is back within a second or two, with the timer still running. If the new version does not start, the old one takes its place
again. Nothing is installed without that click, and *Settings → About* has a switch to stop looking.

## What it costs

Release build, Ryzen 7 9800X3D, Radeon RX 7900 XTX, Windows 11 build 26300, December 2026:

| | |
|---|---|
| Program file | 5.0 MB, nothing beside it |
| From starting it to seeing the bar | 120–150 ms |
| Private memory, one 1080p screen | 25 MB; 36 MB after Start has shown its apps |
| Private memory, three screens | 37 MB |
| Processor while nothing is touched | 0.4–0.9 % of one core (of sixteen), with the memory, processor and disk islands on |
| The guard process | under 1 MB |

The interface sleeps between events, and the compositor moves things at the refresh rate of each screen without it. Processor
time at rest comes from reading the load for the islands every two seconds, and from the sound wave while music plays. A clock
that shows the seconds (*Settings → General → Seconds in the clock*) wakes it once a second more.

## Privacy

There is no telemetry and no account. One thing is on from the start, and can be switched off under *Settings → About*: a few times a
day Smooth asks GitHub whether there is a new version. GitHub sees what it sees of every visitor, an address and the name of the program. Everything
else talks to the network only once you switch it on:

| | |
|---|---|
| New versions | nothing about you or your computer, to [GitHub](https://github.com/fursonek/smooth/releases) |
| Weather | what you type to find your town, then its coordinates, to [Open-Meteo](https://open-meteo.com) |
| GitHub activity | your public contributions page, once you enter a user name |
| Calendars | the `.ics` addresses you add |
| AI plan limits | the `https://` addresses you add, if any |
| A set of icons | the names of the icons asked for, one by one, to the set's repository on GitHub |
| Words of the song | the title and the artist of each song that plays, to [lrclib.net](https://lrclib.net), a free collection of song texts |
| Money in search | nothing about you or what you typed: the list of the day's rates is fetched from the [European Central Bank](https://www.ecb.europa.eu), at most twice a day and only when an amount of money is typed |

What you open from the search is counted in a file on your computer, so that it comes first the next time; switch that off and the
file is emptied. Login codes are found by looking at notifications on your computer, stay there, and are never written to the disk unless you
pin one. The clipboard list, pictures included, is a folder on your computer and nothing else. It can be switched off, told to
forget what is older than an hour, a day, a week or a month (*Settings → Privacy → Forget what I copied*), and
leaves out what password managers mark as private. AI plan limits come from files T3 Code, the Claude app and Codex keep on
your computer and from the status line of Claude Code, which you can connect and disconnect in the settings; Smooth never
signs in anywhere for them. The pictures of people in notifications come from the list of notifications Windows keeps, which
is only read while the home panel, the pill or login codes need it.

## Limits from anywhere

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
can put a limit on the bar:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` is a date or Unix seconds, `minutes` is how long the limit runs; both
may be left out. For several accounts, give a list of these, or `{"accounts": [...]}`. The file is read again every few minutes.

## Other programs in the island

Any program or script can say what it is doing, and the island shows it next to the clock: a title, how far it is, a countdown.

```
smooth --activity id=render title=Rendering text="Scene 4 of 9" progress=42%
smooth --activity id=tea title=Tea countdown=180
smooth --activity id=render end
```

`id` names it, so that the next call changes it; `progress` is `0.42` or `42%`; `countdown` is seconds until it happens; `seconds` is how
long it stays without news (ten minutes if nothing is said); `icon` is an app or a picture; `open` is what a click opens. It answers with 0
when Smooth took it, 1 when Smooth is not running, 2 when something was wrong with what was said. Only programs of the same user, with the
same rights, are heard, and *Settings → Other apps* switches it off.

**Scripts.** *Settings → Other apps → Scripts* takes a name and a command line. The command runs every minute, hidden, and the last line it
writes stands on the bar under that name: a build, a temperature, a number of messages. `every` (seconds, at least five) and `click` (what a
click opens; otherwise it runs again) are in `config.toml`. They are your commands and run with your rights.

**Downloads** shows a file that is on its way into the Downloads folder and how much of it is there, for browsers that keep such a file
under a name of their own until it is whole. **Join meetings**: when the next event has a link to Zoom, Teams, Meet, Webex, Whereby, Jitsi
or GoToMeeting and begins within five minutes, the island says *Join* and a click opens it.

## Known limits

- See-through windows of other programs and a restyled Settings app need code inside those programs. Smooth does not go there; that stays with Windhawk.

- Virtual desktops and Win+Tab stay with Windows.
- Night light and casting have no public interface, so those tiles open the page Windows has for them.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs, so the Windows key and
  Alt+Tab behave as usual there.
- Some parts have only been tested with made-up data, because the computer they were written on does not have the hardware:
  battery, laptop brightness, joining a Wi-Fi network.
- Not tried at all: touch screens, input method editors, games in exclusive full screen, ARM64.

## The code

| | |
|---|---|
| [`crates/motion`](crates/motion) | springs that can be interrupted at any moment |
| [`crates/shapes`](crates/shapes) | colours, palettes from a wallpaper, rectangles |
| [`crates/compose`](crates/compose) | glass, shadows, text and springs on the Windows compositor |
| [`crates/core`](crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/shell`](crates/shell) | the program |

[docs/FEATURES.md](docs/FEATURES.md) lists what this build adds to the original, and where to switch each thing on.
[docs/DESIGN.md](docs/DESIGN.md) explains how it works and why. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it.
The film and the banner above are code too: see [`film`](film).

## Licence

The program is free software under the [GNU GPL, version 3](LICENSE). `motion`, `shapes` and `compose` can be used in anything, under
MIT or Apache 2.0. Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0.

Smooth is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
