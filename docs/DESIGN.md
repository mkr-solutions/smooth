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

Each monitor has a pair of windows covering all of it:

- the **showing** window has no redirection bitmap, holds the tree of visuals and lets every click through;
- the **input** window is invisible and has a region cut to the islands and panels, so clicks elsewhere reach whatever is below.

One pair per screen, however many islands there are, is what makes a pill able to grow into a panel without any window being
resized. With *Floating panels* enabled, the same pair draws the panel separately and leaves the islands in place. The panels of an island
that is hidden open that way too, so Start and quick settings are always there.
Neither window ever takes part in Alt+Tab, Win+Tab or “show desktop”.

Above the painted content come live window pictures from the window manager (`compose/thumbs.rs`).

## Glass

A `Glass` is a backdrop, a tint, a rim, a shadow and content. All of them are tied by expressions to **five numbers in one property
set**: x, y, width, height, corner radius. The springs run on those numbers. The parts cannot drift apart while the shape
changes, because none of them has a size of its own.

Three backdrops: *live* (blurred windows behind, from the host backdrop brush), *wallpaper* (a blurred picture painted once, the
cheapest that still looks like glass) and *solid* (also used when Windows is told to show no transparency).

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

## Movement

`motion` describes springs by angular frequency and damping, and keeps an exact model of each one that runs. When a movement is
interrupted, the model supplies the position and the velocity at that moment and the next spring starts from there. This avoids asking
the compositor, whose answer would be a frame old.

Measured, because the documentation says otherwise: what the Windows spring animation calls `Period` is `1/ω`, not the time of one
oscillation.

Three things move on layers of their own, so that they never have to know about each other:

- An island sits in a *carrier* (`compose/play.rs`) that takes it over the edge of the screen and back. All islands set out from the pointer: the delay grows
  with the distance to it, and what is close starts smaller and is damped less, so it swings further. That is why the bar looks fullest where the
  pointer is. A carrier that is called back halfway turns around where it is.
- An app icon is two visuals. The outer one glides along the bar and grows under the pointer, by an expression; the inner one is squashed by a click
  and hops.
- The highlight of a button is squeezed, and a round light clipped to the button spreads from the click. It is thrown away afterwards.

To put a moving value somewhere *at once*, start an animation of a millisecond (`glass::put`). Stopping the old one and setting the value looks right
and is wrong now and then: the compositor skips a value it believes to be there already, and does not know where an animation has left it.
For the same reason a spring from a value to the same value is not started at all.

If Windows is set to show no animations, values jump and only short fades remain.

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
A program with no icon in its file is asked for the one its window shows.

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

Slow work (files, network, icons, sound, media) lives on other threads and answers with messages.

## Keys

The low-level keyboard hook has a thread to itself and only runs a small state machine (`platform/keys.rs`, tested key by key). If the hook did
not return within the time Windows allows, it would be removed without notice, so nothing else may happen there. The machine also compares
its idea of the held keys with the real one, since key releases disappear behind the lock screen and administrator prompts. Alt is
the exception while Windows has not known of it since it went down: then another program is holding it back (*Grab And Move* of
PowerToys does, until the next key), and it counts as held for as long as the keyboard repeats it and while the windows are gone
through (`Machine::agree`, `ALT_HELD_BACK`). Without that the first Tab went to Windows, which opened its own switcher. And a release always
goes where its press went: if Windows saw Ctrl go down and not come up, it would stay down for every program.

Windows opens its own Start when Win is released and no other key came in between, so a key without a meaning is slipped in. While some games
run, even minimised, Windows takes no keys from other programs. That is tried out at every press of Win. If it fails, Windows never hears
that Win is down, and what it would have done with Win+E and the like is done by the shell (`Key::Native`). In a game only Win on its own and Alt+Tab
are taken, everything else stays with Windows.

Not everything that changes the volume is a key. A gesture on the touchpad goes straight to Explorer, which shows its bubble. When that window
appears and the volume changes at the same moment, the window is hidden and the pill speaks instead (`core/bubble.rs`). One without the other is
somebody else's business: a program that sets the volume by itself, or the brightness, which has the same window.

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
picture, so the same one is never there twice. There is room for 60 pictures and 150 other things; what is kept for good does not count.
Who wants it forgotten sooner says after how many hours (`feeds.forget_hours`, 0 for never; `Stash::forget_before`). No clock runs
for that: `App::forget_old_clips` looks when something is copied, when the list opens, at the start and when the time is chosen.

Pasting is a short wait rather than an action. The thing goes on the clipboard, the window from before gets the keyboard back, and Ctrl+V is only
pressed once that window has had it for a moment and *every key is up*. An Enter still held down would repeat in the other window, and in a chat that
sends the message. If the window does not come, or runs as administrator, it stays with copying, and the pill says so.

A picture counts as a screenshot if it comes from a program that takes them, or right after the keys for one. It then flies from
the pointer to its place in the pill. While the editor of the Snipping Tool is in front, each stroke copies the picture again;
only the last version is worth keeping, so it replaces the one before.

Windows runs a drag in a loop of its own until the button is let go. That loop has a thread for itself (`shell/take.rs`), which borrows the state of the
mouse from ours, or the bar would stand still for as long. Only copying is offered, so no program can take the file out of the list.
The picture on the pointer is ours: Windows draws one only over programs that ask for it, and none on the way there. It leans back from the way it
goes, and a screenshot that nobody took flies back into the pill.

## Taskbar

1. `hide` writes the current state of the taskbar to `taskbar.txt`, then sets it to hide itself and hides its windows. While the file
   exists there is something to put back.
2. The guard process waits for the main one to end, for whatever reason, and puts it back. It is started by an intermediate process that ends at once,
   so it does not belong to the process tree of the main one and “End process tree” does not reach it.
   If Explorer is down at that moment, the guard keeps trying for ten minutes.
3. If both die, the next start (or `smooth --restore`) finds the file.
4. If Explorer restarts, it broadcasts `TaskbarCreated`. The new taskbar is hidden again.

Whoever asks Explorer for something waits for its answer. That is what the thread `taskbar` is for: the interface only ever leaves a
request there and goes on, even if Explorer never answers. On the way out it waits two seconds, and leaves the rest to the guard.

The bar reserves its strip as an ordinary app bar, so maximised windows end above it. A bar that hides by itself reserves nothing.
When our tray host forwards an app bar message to Explorer, it re-allocates the shared `APPBARDATA` block for Explorer's process and
copies Explorer's updated rectangle back, so in-process, elevated, and third-party app bars work without spawning helper processes.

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

- The islands are one row in the middle of the screen. A pill that comes out alone takes the middle itself, and slides to its place in the row
  if the rest of the bar follows.
- A pill that was switched off comes into the row only for a notification, a code, a screenshot or the volume, and leaves again.
- The settings stay open while other windows are used, unless one of them goes full screen on that monitor. Every other panel closes.
  Where minimised windows wait on the bar the settings have a place to wait too (`overlay::put_away`), so there they are put away
  when another window takes the keyboard, and by a button of their own; a dialog of this program (`wins::own`) is no other window,
  and a click on the bar takes no keyboard away. Their × is then `Act::Leave`: closed and forgotten.
- Settings that are closed, or give way to another panel, are put away rather than gone (`State::settings_kept`, `App::keep_settings`):
  for ten minutes (`SETTINGS_KEPT`, one timer, `Tick::Kept`) they stand among the minimised windows on the bar, and whatever opens
  the settings with no page in mind opens the page they were on (`state::settings_page`). A page that is asked for is that page.
- With nothing to show, the window is hidden too, so the system can hand the screen to a video or a game directly.
- The input window keeps a thread of two pixels along the edge. Touching it lights up the place at once, and 30 ms later the bar comes out
  from there. It leaves once the pointer is 80 units away.
- Over what is full screen the bar has to be meant (`Beckon` in `shell/overlay.rs`): the pointer rests for a third of a second at the edge, where
  the islands would be. A video has buttons down there. It leaves with the pointer, or after three seconds without a move, since a pointer
  is often put down there to be out of the way.
- A game has the edge to itself, without the thread, for in many of them the pointer wanders about unseen while the mouse turns the view. So has
  a program whose name Windows does not tell. A pointer that is hidden or locked in does not call the bar either.
- The space between an island and the edge belongs to the island. The pointer that called the bar is right there, so it already points at something,
  and the edge is easy to hit.
- To notice windows that come close, Smooth listens to the end of every move, and to changes of place only from the thread of the window in
  front: listened to globally, they are reported for everything that moves, the pointer included. A look every two seconds catches the rest.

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

A preview dragged out of the bar becomes a card of its own (`Overlay::haul`). It follows the pointer without a spring, on every
screen it touches, so between two screens each shows its part. The outline is where the window will go; no outline means that
letting go changes nothing: over the bar, over the place the preview came from, or on the same screen for a maximised window.

`wins::landing` works that out from the window as it is now, and `wins::move_to` does it. An ordinary window keeps its size,
corrected for the scale of the other screen, and its invisible edges do not count. A maximised one has to be restored first:
Windows keeps it on its screen otherwise. Everything is posted, never sent, so a program that hangs cannot take the bar with it.

The live picture is moved, not registered again, or it would blink with every step of the mouse.

## Notification-area icons

Programs send their icons to the window of class `Shell_TrayWnd`. Smooth has one of the same name in front of Explorer's, reads each request, and
passes it on unchanged, so Explorer stays up to date and takes over without a gap when Smooth ends. The layout of those requests is
not documented by Microsoft; the notes of the [ManagedShell](https://github.com/cairoshell/ManagedShell) project (Apache-2.0) were the source.
The parser accepts any bytes without panicking.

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

Plan limits are read, never asked for. `core/usage.rs` turns each source into the same accounts: the files T3 Code refreshes in
`~/.t3/caches` (only the limits; the rest of those files is left alone), the sessions Codex writes down, what Claude Code hands to its status
line, the history the Claude app keeps of its percentages (without when they start over; that is taken from another reading if one knows), and files or addresses in a format of our own. The same account from two sources is one account, with the newer numbers. An
account T3 Code has not refreshed for a day longer than the others is a leftover and is not shown. Numbers, bars and rings say what is left, unless the settings ask for what is used.

The agents of T3 Code come from its database, `userdata/statev2.sqlite`. It is opened read-only and only for the length of one query (3 ms on a
database of 1.2 GB), because T3 Code replaces the file when it tidies up, and only after its write-ahead log has changed. The query asks for
titles and states, never for messages. `core/agents.rs` decides what they mean, by the rules T3 Code applies itself. A database this does not
understand is the same as none.

Windows gives other programs the words of a notification but not its picture. That is in the original text, which Windows keeps in
`wpndatabase.db`; it is opened read-only, with the SQLite that comes with Windows, and only when there is a new notification. That there is one shows in the size and
the time of that file and its write-ahead log: asking Windows for the list takes several calls into another process for every notification in it, which with
50 of them was all the work an idle Smooth did (`core/looks.rs`). If reading ever stops working, the icon of the app
is shown instead.

On some computers asking for the list makes Windows write that file anew, and then every look called for the next one: megabytes
written every second for nothing. So the mark is taken again right after asking (`Looks::seen`), and where marks keep coming
although no look finds anything new, they are believed less and less often (`Looks::in_vain`), until one does.

The same text can say where a click leads. An address that anybody can open is opened; what only the sender understands is not guessed at, and the app
comes forward instead. A message never puts a window away, as a click on the icon does.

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
SHA-256 sum. The sum is the one GitHub works out for every uploaded file, and nothing is run before it matches. It guards against a broken download, not
against somebody who can publish releases here; that would take a signature.

A running program cannot be overwritten, but it can be renamed. So:

1. The download goes next to the program as `smooth.new.exe`, and has to answer `--version` with `Smooth x.y.z`, the version it was announced as.
   A file for another processor, or one that a virus scanner took away, fails here, while nothing has changed yet.
2. The program is renamed to `smooth.old.exe`, the new one to `smooth.exe`.
3. `smooth.old.exe --handover` waits for the running copy to end, starts the new one and watches it for 20 seconds. If it ends badly or has no
   windows by then, the names are changed back, the old version starts, and says what happened.
4. The new copy deletes `smooth.old.exe` once that is over.

So two things have to stay as they are, because older versions rely on them: the name of the file in a release, and the answer to `--version`.

GitHub answers “not found” for a repository that is not public. In that case Smooth asks `gh`, GitHub's own command line tool, if it is installed;
it signs in by itself, and Smooth never sees a token.

## What search learns

`core::habits` counts what is opened from either search, by the same key. A use counts half after thirty days, and the count adds
to the match by its logarithm and never more than 250: enough to lift the beginning of a word over the beginning of a name once
something is opened a lot, never enough to beat a name typed in full. Sums, timers and searches of the web have no key and are not
remembered. The file is `habits.json`; switching the setting off empties it.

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
| `config.toml` | settings; a wrong value falls back alone, an unreadable file is kept as `config.broken.toml` |
| `todos.json`, `events.json`, `stash.json`, `screen.json` | your data |
| `habits.json` | what was opened from the search, and how often |
| `rates.json` | the rates of the day, where money is converted |
| `stash` | the pictures that were copied |
| `taskbar.txt` | there only while the taskbar is hidden |
| `timer.json` | there only during an update: the timer that was running |
| `update.json` | which version ran last, and which one you have been told about |
| `claude.json` | the last plan limits Claude Code reported |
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
- `smooth --render <view> out.png [light] [pl|ru] [scale=1.5] [wall=picture.jpg]` paints one view with made-up data and no window: `bar`, `home`,
  `month`, `notes`, `start`, `search`, `clips`, `clips-pictures`, `shot`, `quick`, `wifi`, `sound`, `weather`, `switcher`, `settings-look`, `widget-ai`, `folder`, `folder-bar`, `pill-timer`, `update`, `updating`, `topbar-all`, `topbar-scripts`, `docked-activity`,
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
- Replacing Win+Tab and virtual desktops: Windows has no public interface for them.
- A window that grows out of its icon when it opens and shrinks into it when it closes: another program shows its window when it
  likes, and of a window that closed there is no picture left. Minimising is different, the window is still there.
