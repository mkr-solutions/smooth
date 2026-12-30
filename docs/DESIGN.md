# How Smooth works

This is the map: what the parts are, which rules hold them together, and the reasons that cannot be read from the code.

## Rules

1. **The taskbar can always be brought back.** Everything that touches it is written so that the program may die on the next line.
2. **Nothing runs when nothing happens.** The program sleeps in `GetMessageW`. There are no frames, no polling for things that can
   announce themselves, and what must be polled (processor load, for example) is polled only while it is on screen.
3. **What moves is moved by the compositor.** The program says where things should end up; Windows' own compositor gets them
   there, on its own thread and at the refresh rate of each screen. A busy program does not make a movement stutter.
4. **What can be decided without Windows is decided in `core`** and has tests.
5. **No guest code in other programs.** No injection, no hooks inside other processes, no changed system files.

## Crates

```
motion   springs; no dependencies            ┐
shapes   colours, palettes, rectangles       ├ MIT or Apache-2.0, usable on their own
compose  glass, text, small moving parts     ┘
core     settings, dates, search, parsers, which button belongs to which window
platform windows, keys, sound, media, network, notifications, taskbar, tray
shell    state, views, input, and the loop that ties them together
```

`compose` knows nothing about the shell, `platform` draws nothing, and `core` has no Windows in it.

## One screen

Each monitor has a pair of windows:

- the **showing** window has no redirection bitmap, holds the tree of visuals and lets every click through. It is as deep as the bar, and
  covers the screen only while something is open or moving, so that programs that let you pick a window find yours;
- the **input** window is invisible and has a region cut to the islands and panels, so clicks elsewhere reach whatever is below.

One pair per screen, however many islands there are, is what makes a pill able to grow into a panel without its window changing size on the
way: it has the whole screen before the first frame and until the last. With *Floating panels* enabled, the same pair draws the panel
separately and leaves the islands in place. The panels of an island
that is hidden open that way too, so Start and quick settings are always there.
Neither window ever takes part in Alt+Tab, Win+Tab or “show desktop”.

Above the painted content come live window pictures from the window manager (`compose/thumbs.rs`).

What differs between screens is in `bar.screens`, by the path of the device (`util::monitor_names`), because the names and numbers of Windows
change with a restart. Only the difference is kept, so whatever is set for all of them still reaches every screen. A screen
on its own follows the settings for all, and when none of those connected should have a bar, the main one has it.

## Glass

A `Glass` is a backdrop, a tint, a rim, a shadow and content. All of them are tied by expressions to **five numbers in one property
set**: x, y, width, height, corner radius. The springs run on those numbers. The parts cannot drift apart while the shape
changes, because none of them has a size of its own.

Three backdrops: *live* (blurred windows behind, from the host backdrop brush), *wallpaper* (a blurred picture painted once, the
cheapest that still looks like glass) and *solid* (also used when Windows is told to show no transparency). Before version 2004 of
Windows 10 there is no *live*, and the wallpaper stands in. From there to Windows 11 it needs a call without documentation
(`util::see_behind`).

While power is saved (`State::saving`, by default while Windows saves energy), the wallpaper takes the place of live glass, the springs are
the calm ones, and nothing moves without end: no sound wave, no title that scrolls by. Windows says when that begins and ends; nobody asks it.

In a contrast theme (`State::contrast`) every colour is one of the theme, the glass is solid and has no shadow, and `Palette::edge` is set:
`Ui::plate` and `Ui::chosen` draw an outline then, where a faint fill would not be seen.

The live backdrop shows what is behind the *window*, never the glass below in the same window. So a menu, which opens over panels, has a second
blur between backdrop and tint that takes care of those (`Glass::over`).

*Liquid* glass is the same glass with less tint, a line that is bright where light from above would be caught (the upper lip, and again
the lower one), a second, wider line inside it for the thickness of the glass, and a sheen on its upper part that is as tall on a
panel as on an island. The compositor has no effect that bends what is behind, so nothing is bent. What is painted in the accent
colour is a piece of coloured glass then (`Ui::accent`): lighter above, not quite opaque, with a line of light around it. A flat
colour looks stuck on.

A glass can be *docked* (`Glass::dock`): a sixth number makes all its parts run that far past its upper edge, while what is on it stays
where it was. At the top of a screen its upper corners are then out of sight, and it grows out of the edge. Two small pieces, the ears,
round it off towards the edge on both sides. They are a square with a circle taken away, drawn as a thick ring, since the compositor
clips to no such shape; they have the tint but no blur under them, which nobody sees at that size. The line around a docked glass is
one line: it starts at the edge of the screen, goes around an ear, down the side, and is no brighter there than on the ear. The upper
lip, where the light would be, is out of sight.

Windows draws a live backdrop again only where something in front of it changes. After a panel has closed, the islands could stay grey until the
pointer passed over them, so they get a veil too faint to see for a moment (`Glass::freshen`).

## Movement

`motion` describes springs by angular frequency and damping, and keeps an exact model of each one that runs. When a movement is
interrupted, the model supplies the position and the velocity at that moment and the next spring starts from there. This avoids asking
the compositor, whose answer would be a frame old.

A folder in Start has its own sheet. It grows from the icon's position in the scrolled grid with the panel spring and
returns to it with the retreat spring. The sheet stops taking clicks as soon as it starts to close. Reopening the same
folder during that movement reuses the sheet and reverses the springs and fades.

Measured, because the documentation says otherwise: what the Windows spring animation calls `Period` is `1/ω`, not the time of one
oscillation.

Three things move on layers of their own, so that they never have to know about each other:

- An island sits in a *carrier* (`compose/play.rs`) that takes it over the edge of the screen and back. All islands set out from the pointer: the delay grows
  with the distance to it, and what is close starts smaller and is damped less, so it swings further. That is why the bar looks fullest where the
  pointer is. A carrier that is called back halfway turns around where it is. Before it leaves, the bar lifts a little, most where the pointer was. That is
  only the speed it sets out with, so it is gone as soon as without.
- An app icon is two visuals. The outer one glides along the bar and grows under the pointer, by an expression; the inner one is squashed by a click
  and hops.
- The highlight of a button is squeezed, and a round light clipped to the button spreads from the click. It is thrown away afterwards.

To put a moving value somewhere *at once*, start an animation of a millisecond (`glass::put`). Stopping the old one and setting the value looks right
and is wrong now and then: the compositor skips a value it believes to be there already, and does not know where an animation has left it.
For the same reason a spring from a value to the same value is not started at all.

If Windows is set to show no animations, or `look.animations` says so, values jump and only short fades remain.

## Painting

A view is a function `fn(&mut Ui)`. It draws itself and, in the same pass, records what it is made of: clickable spots with their action and
accessible name, and things that must move (progress, wave, caret, running text). The record is then used for hit
testing, keyboard focus, hover frames and screen readers. There is no tree of widgets that could disagree with the picture.

Everything that changes has a topic (a bit). A message sets bits, and a surface repaints if it cares about one of them. Long lists are
painted in strips, only near what is visible.

Direct2D draws into composition surfaces. The device is WARP, Windows' software rasteriser: the pictures are small and
rarely change, and on the computer this was written on the driver of a hardware device alone took the program from 31 to 110 MB. The blur, the springs and the blending are done by
the compositor on the graphics card either way. The device can be lost at any time, so everything on it can be rebuilt.

Icons are taken straight from the files they are in. The usual way, `IShellItemImageFactory`, leaves every icon it has touched in a list of the shell's, at
256×256 and for as long as the process lives, which made 48 MB for some 230 apps.
A program with no icon in its file is asked for the one its window shows, and so is a shortcut to one.

## The loop

```
wait → window procedures write events into a queue → events and messages from
threads change the state and set topics → repaint what cares → publish names
for screen readers → wait
```

A window procedure only writes down what happened. Nothing re-enters the program halfway through a change, which is what makes one
mutable `App` possible without locks.

Five things learned the hard way:

- wait in `GetMessageW` with a timer, not in `MsgWaitForMultipleObjects`: the compositor sends out changes from inside `GetMessageW`;
- `GetMessageW` handles *sent* messages without returning, so an event written down there is followed by a posted one;
- the dispatcher queue controller must live as long as its thread;
- the compositor works in the apartment that threads without one of their own share, and Windows takes that one down with the last
  thread in it. A job thread that ended while the compositor was being made ended the program: two tests that met did so one run in
  twenty. `Gfx::new` keeps the apartment for good (`keep_apartment`);
- do not touch the compositor in a tick that changes nothing, because every touch makes it draw a frame.

Slow work (files, network, icons, sound, media) lives on other threads and answers with messages. What the user keeps is written by
one thread, in order (`Writer` in `core/store.rs`), and the program waits for it only at its end.

## Keys

The low-level keyboard hook has a thread to itself and only runs a small state machine (`platform/keys.rs`, tested key by key). If the hook did
not return within the time Windows allows, it would be removed without notice, so nothing else may happen there. The machine also compares
its idea of the held keys with the real one, since key releases disappear behind the lock screen and administrator prompts. Alt is
the exception while Windows has not known of it since it went down: then another program is holding it back (*Grab And Move* of
PowerToys does, until the next key), and it counts as held for as long as the keyboard repeats it and while the windows are gone
through (`Machine::agree`, `ALT_HELD_BACK`). Without that the first Tab went to Windows, which opened its own switcher. And a release always
goes where its press went: if Windows saw Ctrl go down and not come up, it would stay down for every program.

The key above Tab is known by its place, because what it types depends on the keyboard. With Alt it goes through the windows of the app in
front, but only when that is switched on: Japanese input methods and some editors use this shortcut.

Windows opens its own Start when Win is released and no other key came in between, so a key without a meaning is slipped in. While some games
run, even minimised, Windows takes no keys from other programs. That is tried out when Win goes down in a game, and outside of one once Windows
has refused a key, until it takes one again. Not at every press: other programs see that key too, and Telegram lost the next letter over it. If it
fails, Windows never hears that Win is down, and what it would have done with Win+E and the like is done by the shell (`Key::Native`). In a game only
Win on its own and Alt+Tab are taken, everything else stays with Windows. A Store app in full screen, or a small one kept on top, gives way to nobody but Windows,
so there Alt+Tab is left to it, too.

The hook hears nothing at all while a program that runs as administrator is in front, and some games have the same effect. There Windows opens its own
Start, whatever we do. But it also tells everybody which window comes to the front. When that is its Start, and the key is ours, theirs is closed with the
command its button has, and ours opens (`shell/start.rs`). While theirs is open, Windows gives the keyboard to nobody else, so it has to go first. If
ours was open already, the key was meant to close it, and it stays closed. Win+E and the like, and Alt+Tab, are left to Windows there.

Who wants the Start menu of Windows can have it. Then the hook leaves Win alone and Ctrl+Esc to Windows, nothing is closed any more, and our button
presses Ctrl+Esc: a hidden taskbar may not listen to its own command.

Not everything that changes the volume is a key. A gesture on the touchpad goes straight to Explorer, which shows its bubble. When that window
appears and the volume changes at the same moment, the window is hidden and the pill speaks instead (`core/bubble.rs`). One without the other is
somebody else's business, such as a program that sets the volume by itself.

The keys for the brightness never reach a program at all, and by the time Windows tells of a change its bubble has been seen. So
`platform/indicator.rs` keeps that window transparent for as long as the pill does the talking. When it opens and the brightness changes at the
same moment, it is closed and the pill speaks; otherwise it is about something else, such as flight mode, and can be seen 150 ms later. A
brightness that changes by itself has no window, and nothing is said. The guard and `--restore` make the window visible again.

## Fingers

A finger arrives as pointer messages and never becomes a mouse: a mouse would stay where the finger was lifted, light things up and open
previews there. What it wants is decided once, in `core/finger.rs`: a tap is a click, resting is the right button, sideways on the bar or on
a slider drags, up and down scrolls. A list that was pushed goes on with a spring whose stiffness follows from its speed and from how far it may
go, so it neither jerks when the finger lifts nor runs over the end. Pens still arrive as the mouse.

What would leave with the pointer, such as a bar called from the edge, stays four seconds after a finger was there.

Tapping a field calls the keyboard of Windows. Where it covers the bottom of a screen, that screen is that much lower until the field is left, so
the bar and its panels move above it. In other programs Windows shows that keyboard by itself, and has no public way to ask for it there.

## The language of the keyboard

Windows has one for every thread, so the label tells about the thread that is typed into (`platform/keyboard.rs`). That is not always the
one the window belongs to: an app from the Store sits in a frame of somebody else, and a console says it belongs to the program in it. For
the console, the window of its input method knows better.

No message tells other programs of a change. The hook gives a hint after the keys that may have made one, the shell hook of Windows sends
`HSHELL_LANGUAGE`, and another window in front is a reason too. Each time a thread of its own looks twice, 60 and 240 ms later. How an input
method writes (あ or A) has to be asked of the other window; that waits 100 ms at most, and only happens for languages that have such a thing.

## Batteries of devices

Windows keeps the battery of a headset, and of anything with the battery service of Bluetooth, as a property of a device that its driver has made.
Reading it asks nothing of the device itself. `core/bluetooth.rs` finds out which device that belongs to: both carry the same container number, and only
without one the names decide. It is read when the quick settings open. While there are rings on the bar, Windows also tells when a device comes or
goes, and the levels are read then and every ten minutes. Without the rings nothing listens. What makers send in their own way, mostly
to a receiver in a USB port, is not known to Windows and not shown.

## Sticks and disks

`platform/drives.rs` lists what can be pulled out: what Windows calls removable and has a medium in it, and fixed disks on USB or FireWire, but never the
one Windows runs from. It is read when a letter comes or goes and when the quick settings open; no rights are needed. Ejecting asks the device
manager of Windows for the whole device with all its letters. A card in a reader is locked and dismounted instead, or the reader would be gone with it.
Windows refuses while a file is open, and the pill passes that on.

## Music in the pill

Pointing at the music brings its keys, 140 ms later, so that a pointer passing by changes nothing. The pill keeps the width it had (`state::Keys`)
until the pointer leaves, also when the next song has another title. Otherwise the keys and the neighbours would run away from the pointer.

The words of a song (`core/lyrics.rs`) are off until somebody wants them. Then lrclib.net is asked once for each song, a little after it has begun,
and what it says stays in memory. Only a recording of the same length is taken, or the words would come at the wrong time. A timer waits for the next
line, and only while it can be seen. All lines share one width in the pill.

## Handing on the keyboard

Start needs the keyboard, so its window is the one in front when something is launched from it. Windows lets a program we start take over from there,
but takes that right back at the next key, and the release of Enter is one. A browser that is running already never had it. The new window would then
lie on top without the keyboard. So whoever starts something says so (`App::expect`), and the first window that is new, or that flashes because it may
not come forward, is brought to the front by us. If the keyboard has moved on in the meantime, nothing happens. If no window comes, the keyboard
goes back to where it was before Start.

## What AirPods say

AirPods, and the Beats with the same chip, broadcast how full they are a few times a second, for the phone that shows a picture of
them. `core::pods::read` reads that: the two and the case in tenths, which of them charges, which is in an ear; the one that speaks
names itself first, so the sides change places with a bit. There is no name in it, so `believe` takes the strongest one, from close
by only, and keeps to it until it has been silent for a while, or the pair at the next table would speak for ours.
`platform::pods` listens with a filter for just this message, passively, and only while a paired device that is called like them is
connected (`State::pods_named`, `App::listen_for_pods`): a radio that listens costs power. Nothing is sent and no driver is needed;
noise control would need one, which is why it is not here. The pill says it once when they come and once when one is nearly empty.
When they come it is drawn, not written: a ring each, which fill up for a little under a second (`pods::filled`, `Tick::Fill`
every frame for that long and not after), and Home has a card of them while they are there. Fewer ears than before stop the music
and more let it go on (`pods::ear`, `App::ear`), but only music that was stopped that way: whoever stopped it by hand has said
what they want.

## What was copied

`core/stash.rs` keeps the list, `shell/clips.rs` does everything with it. Pictures are saved the way they were copied, each in a folder
of its own, so that the file can have a name that says something wherever it is dragged to. The folder is named after the
picture, so the same one is never there twice. There is room for 60 pictures and 150 other things, or for fewer or more if somebody wants that; what
is kept for good does not count. What is to be forgotten after some days goes with the minute of the clock, so nothing runs for it.

The list and its pictures are sealed with the key Windows keeps for the user (`platform/vault.rs`), so another account, or a disk in another
computer, shows nothing. It does not help against programs of the same user. What older versions wrote is read as it is. A picture that another
program is to see, because it is dragged out, opened, drawn on or shown in its folder, becomes an ordinary file before that and stays one: nobody
knows how long the other program comes back to it. A list that cannot be opened is put aside as `stash.bad`.

Text that looks like an access key, a token or a private key is not remembered (`core/secrets.rs`). The patterns are few and strict: a commit, an address
or a page about passwords has to stay. The text in a picture is read by Windows on this computer (`platform/ocr.rs`), and QR codes are made by
`core/qr.rs`, at the lowest level of correction and up to 858 bytes: more would be too fine for the camera of a phone.

Who wants it forgotten sooner says after how many hours (`feeds.forget_hours`, 0 for never; `Stash::forget_before`). No clock runs
for that: `App::forget_old_clips` looks when something is copied, when the list opens, at the start and when the time is chosen.

Pasting is a short wait rather than an action. The thing goes on the clipboard, the window from before gets the keyboard back, and Ctrl+V is only
pressed once that window has had it for a moment and *every key is up*. An Enter still held down would repeat in the other window, and in a chat that
sends the message. If the window does not come, or runs as administrator, it stays with copying, and the pill says so.

A browser drags a picture as names and contents of files that do not exist yet, next to its address as text; mail programs do the same with
attachments. Whatever has the name of a picture is read when it is let go (`shell/drop.rs`), up to 64 MB, because the other program takes it back right after.
It then is a picture like one that was copied. If it cannot be read, its address is kept.

A picture counts as a screenshot if it comes from a program that takes them, or right after the keys for one. It then flies from
the pointer to its place in the pill. While the editor of the Snipping Tool is in front, each stroke copies the picture again;
only the last version is worth keeping, so it replaces the one before.

A download is complete when a browser gives the file its real name, after one such as `.crdownload` or `.part`. While the switch for it is on, a
thread sleeps until a name in that folder changes (`platform/downloads.rs`); it never looks by itself. A click opens the file, but one that would
start something is only shown in its folder.

Windows runs a drag in a loop of its own until the button is let go. That loop has a thread for itself (`shell/take.rs`), which borrows the state of the
mouse from ours, or the bar would stand still for as long. Only copying is offered, so no program can take the file out of the list.
The picture on the pointer is ours: Windows draws one only over programs that ask for it, and none on the way there. It leans back from the way it
goes, and a screenshot that nobody took flies back into the pill.

## Taskbar

1. `hide` writes the current state of the taskbar to `taskbar.txt`, then sets it to hide itself and makes its windows entirely see-through, which
   lets the mouse through as well. While the file exists there is something to put back. To Windows they stay windows that are shown: without
   one, programs that change the keyboard layout stop working. A property on each window says what was done and what it was like before.
2. The guard process waits for the main one to end, for whatever reason, and puts it back. It is started by an intermediate process that ends at once,
   so it does not belong to the process tree of the main one and “End process tree” does not reach it.
   If Explorer is down at that moment, the guard keeps trying for ten minutes. After a crash it starts Smooth again, but not when it
   crashed within a minute, and not after the third crash in a row with less than an hour between them. Then the taskbar stays with Windows.
3. If both die, the next start (or `smooth --restore`) finds the file.
4. The release does not go back up the stack after a panic, because the code for that made up a third of the program. A thread of ours ends where it
   stands, so one feature stops and the rest goes on; each thread needs a name for that. After a panic on the main one the files are still written and
   the taskbar is given back, then the program ends and the guard does its part (`panicked` in `shell/main.rs`).
5. If Explorer restarts, it broadcasts `TaskbarCreated`. The new taskbar is hidden again. It is told to hide itself only if it does not already:
   being told makes Explorer arrange its taskbars anew, and it may show one of them again over that.

Whoever asks Explorer for something waits for its answer. That is what the thread `taskbar` is for: the interface only ever leaves a
request there and goes on, even if Explorer never answers. On the way out it waits two seconds, and leaves the rest to the guard.

The bar reserves its strip as an ordinary app bar, so maximised windows end above it. How high that is depends on the distance from the
edge, which one can choose; the windows hear of a new one only when the slider is at rest. A bar that hides by itself reserves nothing.
Explorer does not always say so when it drops the strip, so the look every two seconds (see *Hiding*) compares the work area too, and asks for
a new strip up to five times in a row.

Windows takes what is maximised along to the new room, but not every time: we have seen it leave all of them where they were, with a gap at the
edge or under the bar. So once the room has changed, on the way out, too, and by the guard after a crash, whatever has not followed is moved by
as much as each side of the room has (`layout::follow_room`). Only a window that filled the old room exactly is touched, and none that is full
screen.

A bar can lie on one strip of glass from side to side, always or while a window fills the screen. The strip is exactly as high as what is
reserved, so no line of the desktop shows between it and a maximised window. The islands on it give up glass, shadow and rim of their own
(`Glass::bare`) and move to the middle of the strip; a panel that grows out of one has them back while it is open. Next to something full screen
there is no strip, and without the setting it is not even built.
When our tray host forwards an app bar message to Explorer, it re-allocates the shared `APPBARDATA` block for Explorer's process and
copies Explorer's updated rectangle back, so in-process, elevated, and third-party app bars work without spawning helper processes.

Windows asks every shell hook where a window goes when it is minimised (`HSHELL_GETMINRECT`) and waits only a moment for the answer. The
main thread may be waiting for the next frame then, so the hook has a thread of its own (`win::listener`). It knows where the icons on the bar
rest and passes everything else on. The animation is still the one of Windows.

## The profiles of a browser

A window can have an app id of its own. Browsers give the windows of every profile but the first the id of the browser and something after a
dot, and next to it the name, the picture and the command of the profile (`RelaunchCommand` and its siblings among the properties of the
window). `wins::profile` reads those, and such a window goes to a button of its own. One that is pinned or hidden is kept in `bar.profiles`,
as nobody can be asked while it has no window. Screen time counts for the browser.

## Windows that are left out

A program can take its window off the taskbar with `ITaskbarList::DeleteTab`, which also puts the property `ITaskList_Deleted` on it. Explorer
goes by a list of its own that nobody can read, so the two may disagree. `wins.rs` says why a window should be left out, and `shown` in
`core/tasks.rs` decides: it stays out unless its app is in `always_show`. The same goes for windows that let clicks through. Tool windows and
windows that belong to another one are never offered.

The menu of an app begins with the files it opened last (`apps::files_of`: the list Windows keeps for the jump list of that app,
which is empty where *Show recently opened items* is off). They are asked for when the menu opens and arrive a moment later, so
they stand at the end of the menu that is away from the bar, and the rows that were there do not move under the pointer. A file is
opened with that app and not with the one Windows would choose (`apps::open_in`: a packaged app is activated for the file, any
other is started with the file after its own arguments, `core::tasks::with_file`). Files dropped on an app open the same way, and
folders still go on the bar. While something is held over an app with windows, its window comes forward after a moment
(`Tick::Spring`), to drop it into.

*Keep the last apps* leaves up to three apps that were closed at the end of the bar (`core::tasks::linger`): an app that loses its
last window and is not pinned is remembered, the oldest goes when there are too many, and one that is opened again or pinned is an
ordinary app again. They are not saved: after a restart the bar begins without them.

## Folders of apps

A folder is a name and a list of apps in the settings (`bar.app_folders`); an app is in one at most. Where it stands on the bar, and the
order inside it, is not kept there: both follow from the one arrangement of all apps, in which the apps of a folder are kept next to each
other. `tasks::fold` then exchanges them for a single button, which has all their windows, so it is marked, lit and alarmed like an app.
What goes into a folder is pinned, or it would leave the folder whenever it is closed; unpinning takes it out.

A dragged app gives way to its neighbours only once it is well past their middle. Around the middle the two could be meant to come
together, and that needs the pointer to rest there for a moment, so that an app passing by on its way along the bar groups nothing.
The button it would go into is lit meanwhile. Letting go makes the folder and opens it with the name selected, ready to be typed over.
A folder left with one app is none: that app comes out too.

## The island at the top

With *Island at the top* the pill is not one of the row (`Bar::docked`, only for a bar at the bottom): `layout::islands` puts it in the middle
of the top edge, docked, and the others close up. Everything that asked for the edge of the bar now asks for the edge of an island
(`State::edge_of`) or of a place on the screen (`layout::edge_at`): what grows out of the pill grows down, what opens next to it opens
below it. Start is far from there, so it opens over the apps, as it does with floating panels.

It is all the same pill, but a small one. It always shows the time, which the status island then leaves out, in the middle of the screen,
and at most one small thing on either side of it: the cover and the bars of what is playing, the ring and the rest of a timer, the next
event and how far off it is (`quiet` in `views/bar.rs`). Both sides are as wide, so the clock does not move. Only news is as large as it is
on the bar: a notification, the volume, a code, a screenshot.

A pointer that comes close opens Home, as one that carries files always did: beside the pill and just below it counts too
(`layout::NEAR`, in `Overlay::to_the_edge`), and it only has to be there longer than it takes to pass by. Nothing has to be clicked, and
it closes when the pointer leaves.

Home under a docked pill is not one long panel but pages (`Leaf`, `State::leaves`): what is playing, the calendar, the timer, the stash,
to-dos, notifications, each only if it is switched on, and one at a time. Its head is as high as the pill and has the clock in the same
place, so the pill seems to grow. A row of small icons at the bottom chooses the page, and so does the wheel, except over a list that has
more to show. The page stays the one that was looked at last; something dropped on the pill, or the key for notifications, turns to
theirs.

Small things are told in a word or two and are gone again (`Hint`, *Notifications → Small things*): the battery charges or has become
low (`power_news`), a paired Bluetooth device has connected (`came`; a watcher in `platform/net.rs` says when to look), Caps Lock is on or
off. The lamp of Caps Lock is read in the keyboard hook when the key goes up; from anywhere else the answer is that of a thread which has
not seen the key. Nothing of this is said in a game. A program that begins to use the camera or the microphone is named the same
way, once (`Msg::InUse`); the mark in the status stays for as long as it does.

*Black island* makes the pill, and what grows out of it, black instead of glass (`State::black`, `Palette::ink`): then it is a piece of the
edge of the screen, like the island of a phone. Each surface asks for its own colours (`Ui::on`, `State::pal_of`), because what is on black
is light whatever the theme. *Keep space for the island* keeps maximised windows below it with a strip of its own at the top
(`Overlay::reserve_top`), which is how a menu bar keeps windows from under a notch. Without it the pill lies over whatever is there.

*Bar at the top* gives the pill company (`Bar::aloft`, `Island::TOP`): the status goes to the corner where a Mac has its clock, the tray
beside it, and at the other end `Island::Front` names the app in front; a click on it is that app's menu. They lie on one strip of
glass from side to side (`Overlay::lay_ledge`, `State::ledge`), which belongs to the screen and not to any of them, and have no glass
of their own while they are no taller than it (`State::on_ledge`, `Glass::bare`): text on a bar, not pills. One that grows gets its
glass back, and keeps it on the way back until it is small again (`Glass::keep`): taken away the moment the panel closes, the panel
would be gone in one frame where it came in three hundred milliseconds. What it showed goes with the glass that closes around it,
evenly and for as long as that takes (`Motion::content_away`, `fade_even`), and not before it. The pill in the middle stays an island on that bar, black if it is to be; the strip and what lies on it are glass like
the bar at the bottom (`State::black`). They grow down from where they are, and stay while the row at the bottom hides (`Side::Top`).
What would touch the pill stays away rather than push it. Up there they are in the way of every title bar, so this always keeps the strip.

Files and text can be dropped on the pill, wherever it is. They go to the stash and can be dragged out of Home again. Somebody who
does not want to see in Home what they copied (*Home panel → Stash* off) still has a tray: what was dropped is marked as such
(`StashItem::dropped`), Home lists only that, and only while there is some or something is on its way. A docked pill shows how many.

Being at the other edge, it is in nobody's way when a window reaches the bar, so it stays while the rest hides. Over what is full screen it
goes with the rest, and comes out for the same things as before. The pointer does not call it at the top: a browser in full screen has
its own things there. It comes with the bar, from the edge at the bottom.

## Hiding

What a screen shows of the bar is one of four things (`Side` in `shell/overlay.rs`): all of it, only the pill, only a panel in the middle
of the screen, or nothing. A pure function decides, from whether the bar is unwanted there (a full-screen window, the setting, a window that
reaches it), whether the pointer called it back, whether something of it is open, and whether the pill has something to say.

- A pill that comes out alone takes the middle of the screen itself, or the end of the bar it is at, and slides to its place in the row if the
  rest of the bar follows.
- Told to show nothing at rest, the pill is not in the row at all (`State::pill_away`). It comes over the edge like one that comes out alone,
  once its neighbours have begun to make room, and a panel that grows out of it brings it back for as long as it is open.
- A pill that was switched off comes into the row only for a notification, a code, a screenshot or the volume, and leaves again.
- The settings stay open while other windows are used, unless one of them goes full screen on that monitor. Every other panel closes.
  Where minimised windows wait on the bar the settings have a place to wait too (`overlay::put_away`), so there they are put away
  when another window takes the keyboard, and by a button of their own; a dialog of this program (`wins::own`) is no other window,
  and a click on the bar takes no keyboard away. Their × is then `Act::Leave`: closed and forgotten.
- Settings that are closed, or give way to another panel, are put away rather than gone (`State::settings_kept`, `App::keep_settings`):
  for ten minutes (`SETTINGS_KEPT`, one timer, `Tick::Kept`) they stand among the minimised windows on the bar, and whatever opens
  the settings with no page in mind opens the page they were on (`state::settings_page`). A page that is asked for is that page.
- With nothing to show, the window is hidden too, so the system can hand the screen to a video or a game directly.
  The thin line that can be left in its place keeps the window there, though never next to something full screen.
- The input window keeps a thread of two pixels along the edge. Touching it lights up the place at once, and 30 ms later the bar comes out
  from there. It leaves once the pointer is 80 units away. At the top and at the right, the thread leaves out the corner with the buttons of a
  window.
- If it is told to, it also comes out while a program wants the user (`State::alerts`, the same that turns the line amber), and stays until that is over.
  Not over something that is full screen, and not while nothing is to disturb.
- Over what is full screen the bar has to be meant (`Beckon` in `shell/overlay.rs`): the pointer rests for a third of a second at the edge, where
  the islands would be. A video has buttons down there. It leaves with the pointer, or after three seconds without a move, since a pointer
  is often put down there to be out of the way.
- A game has the edge to itself, without the thread, for in many of them the pointer wanders about unseen while the mouse turns the view. So has
  a program whose name Windows does not tell. A pointer that is hidden or locked in does not call the bar either. On the screens a game leaves free the bar still takes clicks.
- In Xbox mode every screen counts as covered by a game, and the bar reserves no space. Windows says when that mode begins and ends.
- Pointing at “Show desktop” shows the desktop by the same effect of Windows as the preview of a window, if peeking is on.
- “Show desktop” puts the desktop in front of a program in full screen without minimising it. What is behind the desktop covers nothing.
- The window of a screenshot tool lies over everything, the bar too, and the taskbar would not show it. The bar stays where it is below it, instead of
  leaving and coming back for every screenshot.
- The space between an island and the edge belongs to the island. The pointer that called the bar is right there, so it already points at something,
  and the edge is easy to hit.
- To notice windows that come close, Smooth listens to the end of every move, and to changes of place only from the thread of the window in
  front: listened to globally, they are reported for everything that moves, the pointer included. A look every two seconds catches the rest,
  or every 30 seconds while the screen is off or locked.

## Rows

The bar has three rows of islands: one in the middle of the screen, and one at each end (`bar.order`, `bar.left`, `bar.right`; an island is in
one of them at most). `core/layout.rs` places them.

- The middle row is centred, whatever is at the ends. It steps aside only when one of them needs the room, and they never lie on each other.
- When there is not enough room, the apps take fewer places first, down to four. Then islands go: those that are read before those that are clicked, and
  of these the one furthest from the pill. The pill, the apps and the clock always stay.
- A panel that grows out of an island at an end opens towards the middle, and moves only those it touches.
- A dragged island goes to the place that would be closest to where it is held (`drop_at`). That is worked out from the pointer alone, not from what the
  bar looks like in the meantime, or a wide island would jump to and fro.
- Out in a corner of the screen a click means the island next to it.

## An upright bar

At the left or the right edge the bar is as narrow as it is high elsewhere, and its rows stand below each other. There is one translator for this,
`Edge` with its `Seat` in `core/layout.rs`: a place is so far along the edge, so long, so far from it and so deep. Everything about the bar is said in
these words and turned into `x` and `y` at the end, so there is one bar and not four. Another edge begins all windows anew (`App::start_over`).

- Text is never turned. `Flow` in `views/bar.rs` puts the parts of an island next to each other or below each other, and where that is not enough
  the upright form stands next to the lying one. Meters are always compact there, and names next to icons are left out.
- The pill has a short form in the column. When it has something to tell it lies down into the screen, in the form it has everywhere, over the
  windows (`State::pill_lies`), and none of its neighbours moves. What lasts, such as music or a timer, lies there for 3.5 seconds when it is new and
  while the pointer is on it. Where a panel is open, the short form has to do.
- The column cannot grow into a panel, so all panels open beside it. They unfold from their island and go back into it.

## From right to left

A language that is read from right to left (`@direction = rtl`) turns the whole layout around, and there is no switch for it. The views know
nothing of this. They count from the left as ever, and two places mirror what they do:

- The painter mirrors the place of everything it draws (`Painter::at`), and gives each text its direction: one with Arabic or Hebrew letters is
  read from right to left, any other from left to right, and names inside of it are the work of DirectWrite.
- `Ui::done` mirrors the record of the view once: what can be clicked, dragged, scrolled and typed into. From there on, everything is where it is
  seen, for the pointer, the focus, the animations and the readers of the screen.

What belongs to the layout goes with it: sliders fill up from the right, the scroll mark is on the left, a curve has its newest value on the
left, menus open to the left of the pointer, and the arrows that point back and on are changed for each other. What means the same everywhere stays:
pictures, rings, clock times, QR codes, the digits of a code, the keys of a player and how far a song is. A view keeps such a thing with `Ui::fixed`.

- The lying bar is mirrored like the taskbar of Windows: the first group begins at the right edge, the clock is at the left. The order that is kept is
  the same, so another language changes nothing in the settings, only the first group is called the right one there. `layout::mirrored` says so to the
  few places that think along the bar. An upright bar stays at the edge where the user has put it, and only what is in it is mirrored.
- The arrow keys follow the text in a field, by its first letter, and the layout in a row. Win and an arrow, and going to the neighbour above or
  beside, mean the side of the screen.
- Digits are the ones of the region (`util::zero_digit`) as long as it speaks the language of the interface, or else those of the file (`@digits`). The
  painter puts them in when it draws, next to Arabic letters or alone, so everything behind it counts with `0` to `9`. What was typed or copied keeps
  its own.

## Corners of the screen

A corner of the screen can do something when the pointer is pushed into it (*Settings → General → Screen corners*): show the desktop, show
all windows, open the Task View of Windows, open Start, lock. Each such corner has a window of its own, a few pixels large, that nobody sees; a corner that does nothing
has none. The window for clicks is not made larger for this: one that covers a screen is taken for a program in full screen. Where the
pointer is, not which window heard it, says whether it is in a corner, since the thread that calls the bar back runs through the lower ones.

The pointer has to stay for a moment, so that one passing through does nothing, and has to leave before the same corner does it again.
How long is *Sensitivity* (`Corners::wait`, 60 to 1500 ms; the slider's upper half is for the short waits, where a little is felt most).
Nothing happens while a mouse button is down: that is a window being carried there. Nothing happens over what is full screen either, where
a pointer is put into the corner to be out of the way.

A click on the wallpaper shows the desktop where the user asked for that (`platform::desk`), and the next one brings the windows
back: both are the toggle of Explorer, which knows which windows it put away. Only a hook hears a click on the desktop of another
program, so there is one for the mouse while the setting is on, and none otherwise. It passes on where the button went down and
came up and does nothing else, since every step of the mouse waits for it. Its thread then asks what is there: the desktop, and
by its accessibility the list of icons itself and not one of them. That is asked when the button goes down, because a window that
closes under a click leaves the wallpaper behind. A press that travels is a frame around icons, a key held with it selects, the
second half of a double click is not another click, a click that put a panel of ours away has done what it was for, and whatever
cannot be asked counts as an icon. Not with `--try`, where the
copy in use would undo what this one did.

## Start across the screen

*Start fills the screen* (`search.launchpad`) shows every app as a large icon, the pinned ones first, from below the top edge to above
the bar. Without *Show all apps* it is the pinned ones alone (`start::every`), in a panel no larger than they ask for. It is nobody's panel then (`grows_from`): it floats over the apps like any panel that does, but in the middle of the screen and not
beside its button (`layout::opens_from`), where a wide one leaned against the edge. From top to bottom it is in the middle as well (`layout::settled`), as far as the bar and a pill at the top leave room, so that a few apps do not sit on the bar under an empty screen.

*Behind Start* (`search.behind`, `overlay::veil`) lays one visual over the whole screen, below the bar and the panels, while Start
takes the screen (`Overlay::lay`): the host backdrop with a shade for *Blurred*, or a picture of the wallpaper for *Desktop only*,
a third of the screen's size and barely out of focus, which is read with the other pictures of the wallpaper and only while it is
wanted (`jobs::wallpaper`, `Overlay::cover`). Minimising the windows for real was the other way to that look, and was not taken:
it tells every program that it was put away, has to put them all back in order, and leaves them minimised if this program ends
meanwhile. Where glass is a plain colour, or the picture is not there yet, it is a shade alone. It comes and goes gently in a little more than three times the time of a panel (`Motion::popover`, `glass::fade_gently`), so it follows the speed that was chosen and stands still where nothing moves. Coming, the picture of the desktop settles from a little closer; going, it only fades, because the usual easing does most of its way at once and a picture that jumps while the windows show through it looked like a flash. It is removed
from the tree once it is gone, so nothing is blurred when Start is closed. Typing makes it the search as
before, at the size of the search. Icons are loaded as large as they are drawn (`App::icon_size`), which empties the cache of icons
when the setting changes.

A pinned app in Start can be dragged to the place of another (`Grab::Pin`, `Input::drag_pin`). Its tile is called `start:` and the
app (`config::start_key`); the one under the pointer is found among the tiles on the screen (`core::layout::cell_at`) and
`Config::reorder` moves it there in `bar.start_pins`, which is written down the first time if Start showed the pins of the bar
until then. The tile stays where it is drawn and is darker while held: the grid is the picture of the order.

Folders in Start (`bar.start_folders`) are of the same kind as those of the bar but a list of their own: the bar groups what is
open, Start what is at hand, and an app may well be in one of each. `bar.start_pins` stays a plain list of apps, in which the apps
of a folder are kept next to each other; `Bar::start_tiles` shows a folder where the first of them is, so there is no second
order to keep in step. `core::layout::over` says what a held tile does over another: around the middle it waits (`Tick::Onto`,
as on the bar) and is marked to join, beyond the middle it takes the place; from another row either side of the middle will do,
as there is no "beyond" there. `Bar::start_combine` and `Bar::start_move` do the rest. Only one panel is open at a time, so a
folder opens inside Start (`State::start_folder`, `views::start::opened`), and typing is still the search.

## The genie

*Genie when minimising* (`look.genie`) sends a window that is minimised into its place on the bar: into its own picture there if
minimised windows have pictures, else into the icon of its app. Windows cannot be told where to (a shell that is not Explorer is never
asked for that place), so its own animation is switched off for as long as Smooth runs, without writing that down
(`util::set_window_animation`, `App::own_animation`), and Smooth draws the way itself. The window manager still has the picture of a
window that is minimised; `Thumbs::fly` takes it in rows of `genie::ROW` lines, and gives every row its own way. A row is a picture
of its own lines only (`rcSource`): the window manager draws the whole source for each picture it is asked for, and a hundred pictures
of a window that fills the screen stood still for half a second. `core/genie.rs` knows the way (`line`): first the sides bend towards
the place, then the lines slide between them into it. A row is drawn inside two frames that slant, one for each side (`Band`,
`Thumbs::Row`), so the sides of the funnel are lines without steps, and for the compositor all of it is written as curves in pieces
(`curve`, `plan`), so that nothing of ours runs while the picture moves. `EVENT_SYSTEM_MINIMIZESTART` says when; the list of windows
is read at once, so that the place on the bar is there to go to. Where the window was is remembered while it is there
(`wins::resting`): once it is minimised nobody says where a maximised or snapped window had been.

A window that is brought back from the bar is simply there again (`App::bring`). It used to come the same way in reverse (`plan`
with `back` still knows that way), but the picture of a window that is just being shown is dark, and so is the window while its
picture is on show: the picture had to go before the window was painted, and the tenth of a second between the two was seen as a
flash at the end of the flight. A way back needs a picture of our own, taken when the window is put away.
Not in a game, and not when Windows is set to do without animations. Maximising has no animation meanwhile.

## Moving windows

Pointing at a preview can show the window whole, if that is switched on. Windows has no public call for it, only `dwmapi` number 113
(`wins::peek`). It ends with whatever closes the previews, and the guard ends it for a program that is gone.

A preview dragged out of the bar becomes a card of its own (`Overlay::haul`). It follows the pointer without a spring, on every
screen it touches, so between two screens each shows its part. The outline is where the window will go; no outline means that
letting go changes nothing: over the bar, over the place the preview came from, or on the same screen for a maximised window.

`wins::landing` works that out from the window as it is now, and `wins::move_to` does it. An ordinary window keeps its size,
corrected for the scale of the other screen, and its invisible edges do not count. A maximised one has to be restored first:
Windows keeps it on its screen otherwise. Everything is posted, never sent, so a program that hangs cannot take the bar with it.

The live picture is moved, not registered again, or it would blink with every step of the mouse.

## Virtual desktops

The public interface of Windows (`IVirtualDesktopManager`) only tells on which desktop a window is. Those that can do more are private and
change from version to version. So the island reads what Explorer writes into the registry (`platform/desks.rs`; the thread that waits for
changes there exists only while the island or the wheel needs it), and presses Win+Ctrl+→ and the like to change something. A notch of the
wheel is a step there, and so is a whole swipe on a touchpad (`core/wheel.rs`).

## Notification-area icons

Programs send their icons to the window of class `Shell_TrayWnd`. Smooth has one of the same name in front of Explorer's, reads each request, and
passes it on unchanged, so Explorer stays up to date and takes over without a gap when Smooth ends. The layout of those requests is
not documented by Microsoft; the notes of the [ManagedShell](https://github.com/cairoshell/ManagedShell) project (Apache-2.0) were the source.
The parser accepts any bytes without panicking.

What was running before Smooth has sent its icon to Explorer already. Smooth asks for it as Explorer does after a restart, with `TaskbarCreated`: everybody
at the start, then those without an icon after 3, 12 and 40 seconds, again whenever Explorer's window was in front of ours for a moment, and when somebody opens the
panel with the icons. No window is asked more than eight times, so all of this comes to an end. A change to an icon we never heard of, which Explorer accepts, brings the icon too if it says enough.

Some messengers let their icon blink when somebody writes, and do nothing else. No message says so, but the picture is blank every other
time. Twice within 2.5 seconds is blinking (`core/blink.rs`): the app turns amber on the bar like one whose window flashes, and the pill names it if it does so for windows.
If the app has no window, a click on either is passed on to that icon, because starting some of these programs again gives a second one. When nothing
has come of it after a second, it is started after all. In general a click on an icon in the notification area may just as well open a menu, so for an app that
does not blink this is a line in its menu, off at first.

Menus of Windows stay on top by themselves, but what a program draws instead often does not. While such a window of a tray icon is in front, ours on
that screen go right below it. A window the taskbar would show does not have that effect, or the bar would be gone for as long as it is in front.

## Badges

`ITaskbarList3` in a program looks for the property `TaskbandHWND` on the taskbar and sends what it is told to the window in it, Explorer's list
of tasks. Ours carries a small window of our own there, `SmoothTasks`, which looks at the badges and passes everything on, so Explorer has them too. Explorer's
taskbar gets the same property, since some versions of Windows keep it in front of ours. What was there is noted next to it and comes back when Smooth
ends, and with `taskbar::restore` after a crash; without the noted window nothing is touched. A program that asked before Smooth was there keeps
talking to Explorer until it is started again. How far a program is with something, such as Explorer with a copy, comes the same way.

The numbers of apps from the Store are not sent to any window. They are in the database that notifications are read from, and `badges.rs` waits for
changes there the same way.

## Search

`core/search.rs` gives every name points for what was typed: the name itself, its beginning, the beginning of a word, first letters, letters
with gaps, and least of all one slip of the fingers. Accents do not count in any language. Commands that end a session and the titles of windows
only match what was typed right. `core/habits.rs` lifts what was chosen before for the same letters.

Pages of the settings and tools of Windows are one short table in `shell/search.rs`, with more words for each in every language. Windows keeps a
longer list for its own search, but it took 17 seconds to read the first time and is full of things this computer does not have.
Files come from the index of Windows. If wanted, they come from Everything instead while that program runs: it is asked with a message to its window and
answers with one (`platform/files/everything.rs`). We never start it, and when it does not answer, the index does.

Shortcuts on the desktop count as apps when they start a program and the Start menu does not have it. The names of files that programs keep for
themselves, such as `node_modules`, are left out.

## What Windows knows about apps

- The pins of its Start menu come from `Export-StartLayout`, once, when the user asks for them. Folders are not in there, only the apps in them. Windows
  keeps its own file encrypted, and we leave it alone.
- The folders of its menu are the folders the shortcuts are in (`apps::sort_into_folders`).
- What an app offers in its menu is in a file named after its id (`platform/jumps.rs`). Microsoft does not document what it looks like. So it is read only when
  that menu opens, and the first thing in it that is not a shortcut ends the reading. Many apps list no files there and leave them to Windows; those come from
  `IApplicationDocumentLists`, which is documented, and only the ones on a disk of this computer that are still there.

## Folders

`Island::Folders` is like the tray: it is on the bar only while there is something in it, so it cannot be hidden, only emptied. The panel
is read anew on another thread each time it opens, because the disk may be asleep or at the other end of a network. An answer for a folder that is
no longer open is thrown away. Nobody watches a folder: what arrives while it is open appears the next time.

`core/folder.rs` decides the order, the names and where the way back ends. At most 240 entries are shown, chosen after sorting, and pictures
are loaded only for those in sight. A file whose content is still in the cloud gets the icon of its kind, since looking into it would download it.
What is dragged out is copied, never moved. A folder can be asked to show only what is of today (`Folder::today`, `folder::since`):
from midnight on the clock here, for the folder itself and not for those within it, which are of today as a whole.

A folder is moved within its island like an app. Dragged out of it, it brings the whole island along. Files dropped on the apps or folders
are pinned if all of them are folders; everything else goes to the stash as before.

Minimised windows can wait there too (`bar.minimised`, `State::minimised_on`), each as a small live picture of itself with the icon of
its app in front of it, at its corner; a click brings it back. The pictures are the same thumbnails of the window manager that the previews use
(`compose/thumbs.rs`), which it also has for a window that is minimised. They lie above everything we draw, so the icon is drawn once
more on a small surface in their own tree (`Out::badges`, `thumbs::Badge`), which is why that tree's device paints with ours. They do
not belong to our glass, so they cannot move with it:
one on an island that moves or leaves is taken away at once and put back when the island is at rest (`Overlay::bar_pictures`,
`Thumbs::keep`), and an island with pictures on it does not rise to the pointer.

The Recycle Bin (`bar.bin`) is the last one in that island. The shell draws its icon, full or empty, so the key of the picture says which
(`icons::BIN`), and how many things are in it is asked once a minute and after anything of ours has touched it, only while it is on the bar.
Files dropped on it are moved there with `SHFileOperationW` and `FOF_ALLOWUNDO`, never past it; emptying is left to
`SHEmptyRecycleBinW`, which asks in the words of Windows before anything is gone. Both run on a thread of their own, since Windows may wait
for an answer. A test that throws a file away is there but not run with the others: it leaves the file in the bin of whoever runs it.

## Limits and faces

Plan limits are read, not asked for, unless the user wants it (below). `core/usage.rs` turns each source into the same accounts: the files T3 Code refreshes in
`~/.t3/caches` (only the limits; the rest of those files is left alone), the sessions Codex writes down, what Claude Code hands to its status
line, the history the Claude app keeps of its percentages (without when they start over; that is taken from another reading if one knows), the readings Orca keeps in `%APPDATA%\orca` (off at first; of each service only the account it read last), and files or addresses in a format of our own. A folder with such a file is watched, so that a change shows at once. The same account from two sources is one account, with the newer numbers. An
account T3 Code has not refreshed for a day longer than the others is a leftover and is not shown. When its `desktop-settings.json` says that it
works in WSL, `wsl.exe` reads the same files there, every five minutes at most and only while that distribution runs: looking must not start it. Numbers, bars and rings say what is left, unless the settings ask for what is used.

Who has several accounts of Claude gives each a folder with `CLAUDE_CONFIG_DIR`, and the status line of each writes a file of its own, named after that
folder. A session that waits keeps repeating the limits it heard last, so a reading only counts if it is not what the same session said before.

The symbols of services (`views/marks.rs`) are outlines of Simple Icons, which are in the public domain (CC0), as short lists of points and always in the
colour of the text. A service without one has its first letter. Where its program is installed, the panel shows the icon of that.

Claude Code and Codex can be asked for the numbers of right now (`shell/ask.rs`, two switches, both off at first). Codex is asked through the server it brings
for editors, `codex app-server`. Claude Code is asked `/usage`, which it answers by itself, with `--safe-mode` so that hooks and plugins stay out of it; if the
answer ever says that it cost something, it is not asked again until Smooth starts anew. Both only while somebody can see the numbers: at most every ten minutes while the panel is open, every
thirty while they are only on the bar, and not when a file has newer ones. `platform/ask.rs` starts them without a window and gives them thirty seconds. They
live in a job that ends them with everything they started. Neither the keys they sign in with nor the addresses they call are any business of Smooth: a service that has no such
command, or whose terms do not allow another program to start it, is left out.

The agents of T3 Code come from its database, `userdata/statev2.sqlite`. It is opened read-only and only for the length of one query (3 ms on a
database of 1.2 GB), because T3 Code replaces the file when it tidies up, and only after its write-ahead log has changed. The query asks for
titles and states, never for messages. `core/agents.rs` decides what they mean, by the rules T3 Code applies itself. A database this does not
understand is the same as none. One inside WSL is not read: SQLite cannot lock it from Windows, and without the lock it could be damaged.

The sessions of GitHub Copilot come from `~/.copilot/session-state` (or `COPILOT_HOME`), where each has a folder with a list of events that only
grows. `core/copilot.rs` follows it: a session is done when an answer ends that wants no tool, and it waits while a question or a request for
permission has no answer. It reads the kinds and numbers of events and skips the words. Lists can have hundreds of megabytes, so the first look is at
the end only, and later ones at what was added. The files of the last two days are looked at every two seconds, and new ones are searched for every 15.
A crash leaves no event, so a session goes on only as long as the process named in its `inuse.<number>.lock` lives. That process and those that
started it also lead to the window: the one of the app, or the terminal. Nothing is looked for while this is off.

OpenCode keeps its sessions in `~/.local/share/opencode/opencode.db`, which is read the way the database of T3 Code is. Since its version 2 a session
says itself how it goes; before that its last message tells. A run nobody has heard of for a while counts as over. What it needs permission for is only
in its memory, so its own notifications are not held back. OpenChamber lets OpenCode do the work, so its sessions are among them.

Windows gives other programs the words of a notification but not its picture. That is in the original text, which Windows keeps in
`wpndatabase.db`. Everything is read from there: it is opened read-only, with the SQLite that comes with Windows, and only when its size or time, or that
of its write-ahead log, has changed (`core/looks.rs`). Windows tells when something is written to that folder, so in between there is only one look a minute, for
those that run out. Asking Windows for the list has it write all of it anew, 280 MB each time with 30 notifications,
which a program that looks for changes takes for one. So that is only done when reading stops working, once a minute at most, and not again until something other than the
question itself has changed the file. Then the icon of the app is shown instead of the picture.

On some computers asking for the list makes Windows write that file anew, and then every look called for the next one: megabytes
written every second for nothing. So the mark is taken again right after asking (`Looks::seen`), and where marks keep coming
although no look finds anything new, they are believed less and less often (`Looks::in_vain`), until one does.

The same text can say where a click leads. An address that anybody can open is opened; what only the sender understands is not guessed at, and the app
comes forward instead. A message never puts a window away, as a click on the icon does.

New ones show in the pill or on a card in a corner. The card lies below whatever is open, and login codes stay in the pill. Whether others see the
screen is only asked when there is something to tell (`platform/privacy.rs`): Windows knows about presentations, screens that show the same, and programs that
take the picture through it. Those that take it from the graphics card go unnoticed.

All banners of Windows share one window. To hide them, it is moved below the screens each time it shows (`platform/wins.rs`). Windows gives it a new
place for the next one, so there is nothing to undo, however Smooth ends. A banner with something to answer keeps its place, and so does one that no
new notification explains.

## Calendars

A `Date` is always a Gregorian one, in the files, in what is typed and in every sum. Another calendar is only a way to show it, chosen under
*Settings → General*: a second one for the small days below those of the month, or one by which months are laid out and days are named. Nothing of
this comes from tables of our own. Windows has it all in its ICU (`platform/calendars.rs`), which is loaded when such a calendar is first needed and
writes a day once: number, month, year, and the way a language puts them together. Where a month begins and ends follows from the numbers of its days
(`calendars::month`), so every calendar of months can be laid out by the same few lines. The lunar ones of East Asia are written as at home, also in
other languages, as Windows does it on its taskbar. Only the Vietnamese one is not in Windows, and is worked out from the moon and the sun
(`core/calendars.rs`).

A week begins with the day the region of Windows says, unless another one is chosen.

## Timers and events

A stopwatch is a timer that counts up, and a break after focus is an ordinary timer. So both are in the same place. Each change is written down at once,
so they also outlive an update and a restart. The sound at the end is the alarm of Windows, played once. Reminders go with the minute of the clock too,
and one that was slept through is still told while its event has not begun. An event only gets a button to join when its text holds an `https` address
of a service known for video calls (`core/ics.rs`): a calendar may come from a stranger.

## Meters

One thread measures the computer, and only while a meter or its panel can be seen: every two seconds for the bar, every second for a panel, every
five next to a game. Hidden, it holds nothing open.

The load of the processor is the number the Task Manager of the same Windows shows. Since Windows 11 24H2 that is the part of the time in which it was
at work. Before, it was how much it got done compared with its normal clock (`% Processor Utility`), which is more when it runs faster than that.

Windows counts for every engine of every graphics card how long it ran for which program (`GPU Engine`), whoever made the card. `platform/counters.rs`
asks for these counters directly. The library that is meant for it (PDH) gives the same numbers, but takes a third of a second and 6 MB to begin with; a
reading takes less than a millisecond either way. `core/gpu.rs` adds up the programs on each engine, and the busiest engine stands for the card. With
several cards the busiest one is shown, and it stays until another has clearly more to do, unless one was chosen by its name. The temperature comes from the
driver through Windows (`D3DKMT_ADAPTER_PERFDATA`), where it tells one, and is asked for only of the card that is shown: a card that sleeps in a laptop
would wake up for it. So one that was chosen does not show it either while it has nothing to do, if it is not the one with the main screen.

The traffic is that of one adapter, the one that leads to the internet or the one that was chosen: what goes through a VPN goes through the real one too
and would count twice. Neither an adapter nor a drive that was chosen is forgotten while it is away. The disk island shows the first drive in the meantime,
the network island nothing, as the numbers of another connection would only mislead.

The list of programs in a panel comes from one answer of Windows about all processes, also those that nobody may open, such as the virus scanner.
`core/stats.rs` counts each to the app it works for, going from parent to parent. A window of its own makes it an app, and so does being started by the
desktop, by a service or by Smooth. The number of a process that ended is given to a new one, so a parent has to be older than its child.

A click on one of them offers to end it, after a question. By then the list may be old, so a process is ended only if its number still belongs to the one
that was started at that moment, and never if Windows cannot go on without it. Neither the desktop nor Smooth can be ended there, nor what belongs to
Windows, unless it has a window.

## Uninstalling

Windows has a list of apps and a list of uninstallers, and nothing that ties one to the other. `core/removal.rs` does, by the name without its
version, the program the entry shows as its icon, and the folder. A folder that holds several entries proves nothing, and two entries that fit equally
well are none. Then, and for everything without an entry, the menu leads to *Installed apps* in the settings of Windows.

Packages are removed by Windows directly, games by Steam, and the rest by their own uninstaller. Quite a few of those ask nothing, so Smooth does, and
names what the entry says: “Git”, not the “Git Bash” that was clicked. As uninstallers copy themselves elsewhere and end at once, the end of the
process means nothing. An app counts as gone when its entry is, and only then do its pins go.

## Updating

`shell/update.rs` does it, `core/release.rs` reads what GitHub says. Smooth looks for a new version 40 seconds after it starts and every six hours, and tells about each
version once. It never installs anything by itself.

A release counts if it is neither a draft nor a preview, its number is higher, and it has a file `smooth.exe` in this repository with a
SHA-256 sum. A program built for ARM64 looks for `smooth-arm64.exe` instead, so neither takes the file of the other. The sum is the one GitHub works
out for every uploaded file, and nothing is run before it matches. It guards against a broken download, not against somebody who can publish releases
here; that would take a signature.

A running program cannot be overwritten, but it can be renamed. So:

1. The download goes next to the program as `smooth.new.exe`, and has to answer `--version` with `Smooth x.y.z`, the version it was announced as.
   A file for another processor, or one that a virus scanner took away, fails here, while nothing has changed yet.
2. The program is renamed to `smooth.old.exe`, the new one to `smooth.exe`.
3. `smooth.old.exe --handover` waits for the running copy to end, starts the new one and watches it for 20 seconds. If it ends badly or has no
   windows by then, the names are changed back, the old version starts, and says what happened.
4. The new copy deletes `smooth.old.exe` once that is over.

So two things have to stay as they are, because older versions rely on them: the name of the file in a release, and the answer to `--version`.

## What search learns

`core::habits` remembers what was chosen from either search for which letters, and lifts it the next time the same letters are
typed. Sums, timers and searches of the web have no key and are not remembered. The file is `habits.json`. Who does not want it
switches it off (`search.learn`): nothing more is learned then, and the file is emptied.

`core::convert` reads an amount, a unit and perhaps another one, with `in`, `to` or the words of the user's language between them
(`@add_into`). A unit alone becomes its counterpart where there is an obvious one, kilometres to miles, and nothing where there is
not. Money is only converted where the user switched it on, since it needs the rates of the day: the daily file of the European
Central Bank, asked for when an amount of money is typed and the rates at hand are older than twelve hours, kept as `rates.json`.

Space shows the chosen file large (`State::peek`, the picture `peek:` of `icons::load`). It means that only after the arrows chose
a row, since otherwise it is a letter of what is being typed.

## Files

In `%LOCALAPPDATA%\Smooth` (or the folder in `SMOOTH_HOME`):

| | |
|---|---|
| `config.toml` | settings; read again when somebody else changes it; a wrong value falls back alone, an unreadable file is kept as `config.broken.toml` |
| `todos.json`, `events.json`, `stash.json`, `screen.json` | your data; `stash.json` is sealed |
| `habits.json` | what was chosen in the search for which letters: the last 400, only apps, tools and pages of the settings |
| `rates.json` | the rates of the day, where money is converted |
| `stash` | the pictures that were copied |
| `taskbar.txt` | there only while the taskbar is hidden |
| `timer.json` | there only during an update: the timer that was running |
| `update.json` | which version ran last, and which one you have been told about |
| `claude.json`, `claude-….json` | the last plan limits Claude Code reported, one file for each account |
| `crash.txt` | the last panic, if there was one; it is not sent anywhere |

Every file is written next to the old one and then swapped in, so a power cut leaves either the old or the new version.

## Minimised windows by name

A small picture of a window says little at the height of the bar, and nothing at all for two documents of the same program. So by default
a window that waits is the icon of its app and a short title (`tasks::short_title` cuts the name of the app off the end; `views::bar::shortened`
puts an ellipsis where it would not fit). Pointing at it opens the preview, which is large enough to tell. Pictures are still there to choose
(`WaitLook`).

## Settings for two kinds of people

`general.advanced` adds pages (`Page::shown`); nothing is hidden from the file. `Config::set_extent` is the short way: just the bar, or
everything, and `Config::extent` says *own mix* as soon as the five switches behind it disagree, or when it was chosen (`general.mix`):
then the page shows those switches under the choice, so that choosing it does something.

A list that can be ordered is a list of rows with a key (`List::sortable`: `island:…`, `status:…`, `tile:…`, `script:…`). A row that is
held moves past the middle of another (`Grab::Row`, `Overlay::rows`), and `Config::reorder` is the one place that knows what the keys
mean. It is pure and has its tests.

The bar at the top takes its colour from `bar.top_black`, apart from the island. Black from edge to edge is not glass, and it has no shadow
either way: a shadow under a strip that touches the edge of the screen only darkens the window below (`Glass::flat`). The clock can leave
the island for the end of the strip (`top_clock`), the island is then a small empty piece of the edge until it has something to say.
A black island in a black strip would be a notch nobody sees. It floats in the strip instead (`State::afloat`): its glass is put away
like that of everything else that lies there (`on_ledge`), and the page paints a capsule a little lighter than the bar, but only
while there is something on it (`bar::bare`). What it opens is black glass from the edge as before.
Small islands can go up beside the tray (`bar.up`, `Island::can_rise`): there they are text on the strip, as the status is.

The buttons of the quick settings are a list too (`QuickCfg`, `Tile`): the built-in ones by kind, the user's own with a name and what
they open. Twelve are shown at most, three rows. What one opens is a command line handed to the shell (`activity::command` splits it; a
path with spaces that exists is one program).

## Switching windows

`core::switch::list` decides who is in the list: the order of use, with minimised windows where the user wants them, only this screen,
one window for each app, or only the app in front. The key above Tab is told by its scan code, since every layout calls it something else,
and only while Alt is down and the switcher is ours. The panel waits `switcher.wait` before it shows, so that a quick press shows nothing.

The order of use is the stack of windows, as the window manager keeps it, with one correction. A window that stays on top is at the
head of that stack whether it was used or not, so a film in a corner would be what every quick press goes to. `App::recent` keeps the
windows that were in front, and `core::switch::by_use` puts those on top where they belong, and one that was never in front last.

The frame around the chosen window does not glide here as it does elsewhere: live pictures are drawn by the window manager above
everything of ours, and the frame would pass behind them on its way (`surface::glides`).

While the switcher shows, its screen takes clicks everywhere (`Screen::mask`), and one beside the windows closes it as Escape does.
Without that the click went to whatever was below and the switcher stayed, since it has no focus to lose.

The same view shows all windows to look at (`App::overview`, `State::overview`): asked for by a corner of the screen, by name in
the search, or for one app from its menu. There is no key held that could end it, so it takes the keyboard like any panel and
stays until a window is chosen or it is sent away; the keys are those of `switch_key`. It has every window of every screen, each
on its own whatever Alt+Tab is set to, the shown ones first (`core::switch::overview`), and its tiles may take most of the screen.

A window found under another name than the shortcut that is pinned for it would get a second button next to the pin.
`core::tasks::pin_of` gives it the pin's name when exactly one pinned shortcut has the name of the window, and an icon the user
chose for an app is used wherever that app is shown (`State::icon`), not only on the bar.

## Windows of other programs

`windows.borderless` and `windows.corners` are two attributes the window manager lets any program set on any window
(`DWMWA_BORDER_COLOR`, `DWMWA_WINDOW_CORNER_PREFERENCE`); nothing is put into another program. They are set when the list of windows
changes, remembered (`App::dressed`), and taken back when Smooth leaves or the setting changes. A test copy that keeps its hands off
(`SMOOTH_TEST`) never does it. Programs with higher rights refuse, which is fine. Anything that needs code inside the other program is
left to tools made for that.

## What other programs say

`smooth --activity …` finds the window of the running copy and sends it one message (`WM_COPYDATA` with a mark of ours, `win::tell`).
Windows does not let a program with lower rights send it, and the message filter is left as it is. `core::activity` reads the lines,
keeps at most eight, and forgets each after ten minutes without news; one timer (`Tick::Activity`) is set for the next one to end, so
nothing runs while there is none. The pill shows the newest (`Pill::Activity`).

A script is a thread that runs its command, hidden, reads what it writes while it runs, and stops it when it takes longer than its pause
(`util::output_of`). The thread ends when its sender is dropped, which is how a change of the list starts them anew. Downloads are found
by watching the folder for names and sizes (`files::watch_folder`, once a second at most, only while switched on), and the calendar gives
the link of a meeting (`ics::meeting_link`: `https` and a known host, nothing else is ever opened by a click on the pill).

## The command palette

`What::Palette` is the search of Start in the middle of the screen, with one difference: a result may be a page (`Sub`) and not an
action. The pages that were gone into are a stack in `State::pages`, and `search::listed` says what the page on top shows: `results`
with a few things exchanged on the first one, and one kind of thing on each of the others, narrowed down by what is typed. The field,
the results and the chosen row are those of Start, so everything that works there works here. It has one size, or it would jump with
every letter, and `core::palette::top` moves the list no further than the chosen row needs.

A terminal with more than one profile becomes a page instead of an app. The profiles come from the settings of Windows Terminal
(`core::palette::profiles`: JSON with comments and trailing commas, hidden ones left out, the default one first), read anew each time
the palette opens, and one is opened with `wt.exe -p`. Everything else that can be done with a result (`Hit::more`, which Start shows on
a card) is a page too, `Sub::More`, with the result itself as its first row; when one of them is done and the palette is still there, it
goes back to the list it came from. Escape takes one step at a time (`core::palette::escape`): what was typed, the page, the palette.

What can be found again can have a short name (`Sub::Name`, kept as `search.names`: the name, and what `search::habit_key` calls
the result). A name typed in full is the first answer of both searches, `search::NAMED` above anything that is only found, and
`search::named` makes the result anew from its key, so a name for something that is gone finds nothing.

Unlike the settings it is asked something and then it goes, so it closes when another window is used although it is in the middle. Its
keys are off by default: Alt+Space belongs to every window and Win+Alt+Space to PowerToys. Both are held back from Windows the way
Alt+Tab is, with a key without a meaning slipped in so that letting go of Alt does not open a menu.

## Sets of icons

The sets are GPL, large, and not ours, so none of them is in the program or in the repository. `core::iconpack` knows where each keeps
its app icons and what it calls the programs Windows knows by another name (`names`: three guesses at most). `jobs::icon_pack` asks for
the apps on the bar only, one file each, into `icons/<set>` in the data folder; a name that is not there leaves an empty `.none`, so it
is asked once. A name is checked to be a plain file name before it becomes part of an address, and a file that only names another
(their way of saying *the same as*) is followed once. `image::svg` draws them with Direct2D, which knows the part of SVG that icons are
made of. `State::icon` then gives the drawing where it would give the icon of the app.

## Which keyboard

With more than one keyboard layout the status names the one of the window in front (`StatusItem::Keyboard`, `State::keyboard`): `EN`,
or `EN-GB` where two of them are English (`i18n::keyboard_code`). The shell hook says when it changes (code 8) and when another
window comes forward, which may have its own; nothing asks in between. A window that does not say, as a console does not, leaves
what was there. A click asks the window in front for the next one, as Win+Space would (`util::next_keyboard`). An item that settings
written before it do not know follows the one it follows by itself (`Config::repair`), not the end of the list.

## The words of a song

*Home panel → Words of the song* (`home.lyrics`, off) shows the line that is being sung where the artist stands, for as long as it
lasts. `core/lyrics.rs` reads the lines with their times, picks the recording that is as long as what plays (another recording has
other times) and finds the line of a moment. The words are asked for once per song, when its length is known (`App::ask_for_words`,
`jobs::lyrics`), from lrclib.net by title and artist; a copy that keeps its hands off (`SMOOTH_TEST`) asks nobody. Nothing is kept
on disk. The second that moves the playhead while the panel is open moves the line.

## Turning off

Hibernate stands with Lock, Sleep and the others where Windows allows it (`session::can_hibernate`, asked once at the start): in the
menu of the power button, in search and on the page of the palette.

## Trying things

- `smooth --try` starts beside the taskbar and takes no keys.
- `smooth --render <view> out.png [light] [pl|ru] [scale=1.5] [scroll=300] [set=status.seconds=true] [wall=picture.jpg]` paints one view with made-up data and no window: `bar`, `home`,
  `month`, `calendar`, `notes`, `notes-many`, `note`, `start`, `start-insert`, `start-new-folder`, `start-folders`, `start-folder`, `start-rename`, `search`, `clips`, `clips-pictures`, `clips-large`, `shot`, `quick`, `wifi`, `sound`, `weather`, `switcher`, `settings-look`, `widget-ai`, `pill-timer`, `pill-weather`, `pill-music-lyrics`, `lyrics`, `bar-quiet`, `update`, `updating`, `folder`, `folder-bar`, `topbar-all`, `topbar-scripts`, `docked-activity`,
  `docked-join`, `quick-own`, `pack`, `settings-arrange`, `settings-icons`, `docked-seconds`, `docked-no-music`, `palette`, `palette-typed`, `palette-terminal`, `palette-more`, `palette-name`, `palette-convert`, `palette-peek`, `overview`, `menu-files`, `settings-names`…
- `smooth --render layers <folder> <view>…` takes views apart: the content without the glass, icons on their own, and `layers.json` with where it all goes.
  Views can have a value there, such as `pill-volume:0.4` or `search:timer 10`. Pictures and the film are put together from these.
- `SMOOTH_HOME` is the data folder. Two copies with different folders can run at once.
- `SMOOTH_SCREEN=1` uses that monitor only, counted from 0; `1,2` uses both. `SMOOTH_TEST=1` is for automatic checks: the program takes neither the focus nor the clipboard.
- `SMOOTH_KEYS=1` lets a `--try` copy take the keys its settings name, to try out those Windows does not need itself, such as the one of
  the command palette. Switch `win_key` and the others off in its settings, or it takes them from the copy in use.
- `SMOOTH_LIFT=70` with `--try` keeps the bar that far from its edge, so that it does not lie on the bar of the copy in use.
- `cargo run -p smooth-platform --example probe -- <part>` prints what the platform layer sees.

## Left out on purpose

- An assistant to chat with: not before 1.0. It needs keys, a renderer for answers, and a good reason to be in a shell.
- Updates that install themselves: a shell should not restart in the middle of something.
- Replacing Win+Tab and virtual desktops: Windows has no public interface for them, so the island uses the shortcuts of Windows.
- A window that grows out of its icon when it opens and shrinks into it when it closes: another program shows its window when it
  likes, and of a window that closed there is no picture left. Minimising is different, the window is still there.
