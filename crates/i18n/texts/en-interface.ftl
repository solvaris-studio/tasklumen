### Tasklumen, texts of the interface that stand in the pictures and in no other document.
### The sentences are in rules.md 6.2, everything below a sentence is in proof.md. Where this file and proof.md differ, proof.md wins.
### Style: short, plain, sentence case, no exclamation mark, no blame. A button says what happens when it is pressed.
### Values arrive formatted, with their unit. $count is a number, for the plural.

## Navigation and title bar

nav-now = Now
nav-processes = Processes
nav-performance = Performance
nav-history = App history
nav-startup = Startup apps
nav-users = Users
nav-details = Details
nav-services = Services
nav-settings = Settings
nav-fold = Show only icons
nav-unfold = Show names
search = Search processes
search-history = Search apps
search-startup = Search startup apps
search-users = Search users
search-services = Search services
search-settings = Search settings
search-short = Search
search-clear = Clear search
window-minimize = Minimize
window-maximize = Maximize
window-restore = Restore
window-close = Close
# The demo in a browser. The second stands after "was not saved:", as the reason.
demo-opens-window = This is a demo. On a real PC, another window opens here.
demo-saves-nothing = the demo saves no files.

## Resources. The same five words everywhere.

resource-processor = Processor
resource-memory = Memory
resource-disk = Disk
resource-network = Network
resource-graphics = Graphics

## Now

also = Also:
now-others = all others
now-free = free
now-recommended = recommended
now-now = now
now-ago = { $seconds } s ago
now-hour = The last hour, minute by minute
now-hour-event = { $time } { $title }, { $length }
now-asked = Asked. { $app } may be waiting for your answer.
now-closed = { $app } has closed.
evidence-open = Show what was measured
evidence-title = What was measured
evidence-reading = Reading
evidence-value = Value
evidence-limit = Limit
evidence-held = Held for
evidence-seconds = { $count } s
evidence-minutes = { $count } min
evidence-hours = { $count } h

## The readings in this table.

evidence-processor = Processor
evidence-interrupts = Signals from hardware
evidence-one-part = One part of the processor
evidence-speed = Speed of the processor
evidence-free = Free memory
evidence-paging = Disk moving memory
evidence-taken = Memory, with the part on disk
evidence-grown = Growth of its memory
evidence-disk = Disk
evidence-latency = Time for each request
evidence-space = Free space
evidence-graphics = Graphics card
evidence-graphics-memory = Graphics memory
evidence-down = Receiving
evidence-up = Sending
evidence-resent = Data sent again
evidence-work = Its part of the processor
evidence-work-disk = Its part of reading and writing
evidence-opening = Apps that are opening
evidence-hung = Not responding

## The same, where Windows said it. They have no value and no limit.

evidence-offline = No internet connection
evidence-restart = Windows waits for a restart
evidence-update = Windows is installing updates
evidence-scan = Windows Security is scanning
evidence-warned = Windows warned: memory is low
evidence-slowed = Windows noted: the PC slows itself
evidence-heat = Windows noted: the PC is hot


## The pictures on Now: their headings, and the words at a line. line-busy, line-low, line-slow and line-full are in proof.md 11.

chart-speed = Speed in the last minute
chart-network = The network in the last minute
chart-network-loss = Data sent again in the last minute
chart-interrupts = Signals from hardware in the last minute
chart-latency = Time for each request in the last minute
chart-graphics = The graphics card in the last minute
chart-graphics-memory = Graphics memory
chart-memory-over = Memory of { $app } over { $time }
chart-space = Free space on drive { $drive }
line-normal-speed = Normal speed
line-interrupts = Too many from here: { $limit }
line-loss = Unreliable from here: { $limit }
device-disk = Disk { $drive }

## One minute is recorded

now-recording = { $count } of { $total } seconds recorded
now-recording-stop = Stop
now-recording-show = Show the recording
now-recording-save = Save as a file

## Cooling tips, the page behind the button of throttle-heat

cooling-title = Cooling tips
cooling-surface = Put the PC on a hard, flat surface, so that air can get in.
cooling-vents = Clean the dust from the vents.
cooling-fan = Check that the fan is turning.
cooling-apps = Close the busiest apps until the PC has cooled down.

## Processes

processes-count = { $count ->
    [one] { $count } process
   *[other] { $count } processes
}
processes-none = { $count ->
    [one] { $count } process is using { $size } of memory.
   *[other] { $count } processes are using { $size } of memory.
}
processes-selected = { $count ->
    [one] { $app } is using { $size } of memory.
   *[other] { $app } is using { $size } of memory in { $count } processes.
}
processes-selected-one = { $name } (PID { $pid }) is using { $size } of memory.
processes-selected-many = { $count } apps are using { $size } of memory together.
processes-found = { $count ->
    [0] Nothing matches “{ $text }”.
    [one] { $count } process matches “{ $text }”.
   *[other] { $count } processes match “{ $text }”.
}
processes-hits = { $hits } of { $total }
processes-show-all = Show all { $count } processes
processes-ask-close = Ask to close
processes-ask-close-many = Ask { $count } apps to close
processes-ask-none = It has no window that could close.
processes-ask-not = Tasklumen cannot ask this app to close.
processes-end = End task
processes-end-many = End { $count } tasks
processes-run = Run new task
processes-columns = Choose columns
processes-part-of-windows = Part of Windows
processes-name = Name
processes-group-apps = Apps
processes-group-background = Background
processes-group-windows = Windows
processes-more = { $count } more, each under { $size }
processes-shared = Drivers and shared memory
role-page = Page
role-extension = Extension
role-graphics = Graphics
role-network = Network
role-storage = Storage
role-audio = Sound
role-video = Video
role-printing = Printing
role-crash-reports = Crash reports
role-helper = Helper
processes-state-efficiency = Efficiency mode
processes-state-paused = Paused
processes-state-not-responding = Not responding
processes-state-update = Installing an update

## The menu of a row, and the question before "End task"

menu-ask-close = Ask to close
menu-end = End task
menu-end-tree = End task and everything it started
menu-efficiency-on = Turn on efficiency mode
menu-efficiency-off = Turn off efficiency mode
menu-details = Show details
menu-file = Open file location
menu-copy = Copy name and PID
end-title = End { $app }?
end-title-one = End { $app } (PID { $pid })?
end-title-many = End { $count } tasks?
end-text = It cannot ask you to save. Unsaved work is lost.
end-text-many = They cannot ask you to save. Unsaved work is lost.
end-text-started = This also ends everything it started, { $count } processes in all. They cannot ask you to save. Unsaved work in them is lost.
end-text-windows = This is part of Windows. Windows may stop working or restart.
end-cancel = Cancel
end-failed = { $app } could not be ended. Windows does not allow this.
efficiency-failed = Efficiency mode of { $app } could not be changed. Windows does not allow this.
file-failed = The program file of { $app } could not be shown.

## A value that cannot be read: a dash, and these words on hover, on focus and for the screen reader

missing-title = { $reading } cannot be read
missing-not-sampled = Measuring
missing-not-supported = Not available on this PC
missing-needs-service = Needs the Tasklumen service
missing-access-denied = Windows does not allow this
missing-source-failed = Could not be read
missing-paused = Paused to save power
missing-partial-title = At least { $value }
missing-partial = { $count ->
    [one] { $count } process cannot be read: { $reason }
   *[other] { $count } processes cannot be read: { $reason }
}

## Performance

range-minute = 1 minute
range-ten-minutes = 10 minutes
range-hour = 1 hour
range-day = 24 hours
range-later = Longer times come with the history of the last 30 days.
performance-stat = Lowest { $low }, average { $mean }, highest { $high }
performance-busiest = Busiest right now
performance-show-processes = Show in Processes
performance-cores = { $cores } cores, two threads each
performance-cores-plain = { $cores } cores
performance-cores-fast = { $cores } fast cores
performance-cores-efficient = { $cores } efficient cores
performance-cores-note = The line above a column is the highest load of the last minute.
performance-nothing = No reading in this time
# For the screen reader. { $name } is a device, or what one does: Processor, Received.
performance-minute = { $name } in the last minute
performance-network-service = Which app uses the network can be shown only with the Tasklumen service.
performance-wifi = Show Wi-Fi name and signal
performance-map = What is in memory
performance-map-rest = { $count } more
performance-map-free = Free
performance-map-shared = Drivers, shared
fact-speed = Speed
fact-base-speed = Base speed
fact-processes = Processes
fact-threads = Threads
fact-handles = Handles
fact-uptime = Running for
fact-cache = Cache L1, L2, L3
fact-temperature = Temperature
fact-available = Available
fact-cached = Cached
fact-committed = Committed
fact-read-back = Read back from disk
fact-paged-pool = Paged pool
fact-non-paged-pool = Non-paged pool
fact-slots = Slots used
fact-answer-time = Answer time
fact-free-space = Free space
fact-type = Type
fact-read = Read
fact-written = Written
fact-in-use = In use
fact-received = Received
fact-sent = Sent
fact-link-speed = Speed of the link
fact-adapter = Adapter
fact-ipv4 = IPv4 address
fact-ipv6 = IPv6 address
fact-graphics-memory = Graphics memory
fact-fan = Fan
fact-power = Power

services-title = { $running } of { $count } services are running.
services-is-running = { $name } is running.
services-is-stopped = { $name } is stopped.
services-is-starting = { $name } is starting.
services-is-stopping = { $name } is stopping.
services-is-paused = { $name } is paused.
services-count = { $count ->
    [one] { $count } service
   *[other] { $count } services
}
services-name = Name
services-what = What it does
services-state = State
services-starts = Starts
services-pid = PID
services-start = Start
services-stop = Stop
services-restart = Restart
services-reading = Reading the services…
services-failed = The services could not be read.
services-unchanged = Nothing on this PC was changed.
services-no-pid = There is no PID. This service is not running.
services-no-description = There is no description. The maker of this service did not write one.
service-running = Running
service-stopped = Stopped
service-starting = Starting…
service-stopping = Stopping…
service-paused = Paused
service-pausing = Pausing…
service-resuming = Resuming…
service-start-automatic = Automatic
service-start-delayed = Automatic, delayed
service-start-manual = When needed
service-start-disabled = Turned off

## What the service of Tasklumen does for an administrator (service.md 6, 7): Start, Stop and Restart of services, and the switches of apps that start for every user. { $name } is the name of a service or of an app.

admin-explain-title = Ask Windows for an administrator?
# { $what } is admin-explain-service or admin-explain-startup.
admin-explain-text = { $what } Windows asks now, and once is enough until Tasklumen quits. While admin access is on, other programs running under your account could use it through Tasklumen: give it up with the shield in the title bar or the menu of the icon when you are done. You see what changes before anything does.
admin-explain-go = Ask Windows
admin-explain-service = Starting and stopping services needs one.
admin-explain-startup = Switching an app that starts for every user needs one.
admin-go-start = Start
admin-go-stop = Stop
admin-go-restart = Restart
admin-go-enable = Turn on
admin-go-disable = Turn off
admin-title-start = Start { $name }?
admin-title-stop = Stop { $name }?
admin-title-restart = Restart { $name }?
admin-title-enable = Start { $name } with Windows?
admin-title-disable = Stop starting { $name } with Windows?
admin-text-start = Windows also starts the services that it needs.
admin-text-stop = Programs that use it may stop working until it runs again.
admin-text-restart = Programs that use it may stop working for a moment.
admin-text-enable = It starts for every user who signs in.
admin-text-disable = It no longer starts when a user signs in. It stays installed.
# { $names } are the names of services.
admin-also-start = { $count ->
    [one] One more service starts with it: { $names }.
   *[other] { $count } more services start with it: { $names }.
}
admin-also-stop = { $count ->
    [one] One service needs it and stops first: { $names }.
   *[other] { $count } services need it and stop first: { $names }.
}
admin-also-restart = { $count ->
    [one] One service needs it. It stops first and starts again afterwards: { $names }.
   *[other] { $count } services need it. They stop first and start again afterwards: { $names }.
}
admin-names-more = { $names } and { $count } more
admin-asking = Asking the Tasklumen service…
admin-approving = Waiting for an administrator to answer the question of Windows…
admin-acting-start = Starting { $name }…
admin-acting-stop = Stopping { $name }…
admin-acting-restart = Restarting { $name }…
admin-acting-enable = Turning on { $name }…
admin-acting-disable = Turning off { $name }…
admin-done-start = { $name } was started.
admin-done-stop = { $name } was stopped.
admin-done-restart = { $name } was restarted.
admin-done-enable = { $name } starts with Windows again.
admin-done-disable = { $name } no longer starts with Windows.
admin-done-start-more = { $count ->
    [one] { $name } and one more service were started.
   *[other] { $name } and { $count } more services were started.
}
admin-done-stop-more = { $count ->
    [one] { $name } and one service that needs it were stopped.
   *[other] { $name } and { $count } services that need it were stopped.
}
admin-done-restart-more = { $count ->
    [one] { $name } and one service that needs it were restarted.
   *[other] { $name } and { $count } services that need it were restarted.
}
# { $why } is one of the reasons below.
admin-not-start = { $name } was not started. { $why }
admin-not-stop = { $name } was not stopped. { $why }
admin-not-restart = { $name } was not restarted. { $why }
admin-not-enable = { $name } was not turned on. { $why }
admin-not-disable = { $name } was not turned off. { $why }
admin-why-error = Windows answered with error { $code }.
admin-why-slow = It did not finish within 30 seconds.
admin-why-critical = Windows stops working without it.
admin-why-protected = Windows protects it.
admin-why-core = It is a core part of Windows.
admin-why-security = It protects this PC. Its own program can turn it off.
admin-why-self = It belongs to Tasklumen.
admin-why-hosts = Other services run in its process.
admin-why-too-many = Too many services need it.
admin-why-gone = It is no longer there.
admin-why-changed = Something changed meanwhile. Look at the list and try again.
admin-why-acl = Windows does not allow it, even for an administrator.
admin-why-unchecked = Tasklumen could not check it, so it leaves it alone.
admin-refused = Tasklumen leaves { $name } alone. { $why }
admin-not-approved = Nothing was changed: no administrator approved.
admin-missing-installed = This needs an administrator, through the Tasklumen service, which this PC does not have.
admin-missing-copy = This needs an administrator, which only the copy of Tasklumen that setup installed can ask for. This copy cannot.
admin-no-answer = The Tasklumen service did not answer. Nothing was changed.
admin-grant-ended = The approval of the administrator has ended. Nothing was changed.
admin-expired = The question was open for more than a minute. Nothing was changed.
admin-lost = The connection to the Tasklumen service broke while it worked. The list shows what runs now.
# The shield in the title bar while an administrator has approved. It cannot be turned off.
admin-shield = Administrator
admin-give-up = Give up
admin-shield-tip = Tasklumen may act as administrator until it quits. "Give up" ends this now.
admin-tray = May act as administrator until it quits

startup-title = { $count ->
    [0] No app starts with Windows.
    [one] One app starts with Windows.
   *[other] { $count } apps start with Windows.
}
startup-count = { $count ->
    [one] { $count } entry
   *[other] { $count } entries
}
startup-reading = Reading the apps that start with Windows…
startup-failed = The apps that start with Windows cannot be read.
startup-nothing = No app starts with Windows.
startup-on = Start with Windows
startup-off = Do not start
startup-starts-with = { $app } starts with Windows
startup-asks = Windows will ask you to approve
startup-name = Name
startup-impact = Slows the start
startup-publisher = Publisher
startup-starts = Starts
startup-high = High
startup-medium = Medium
startup-low = Low
startup-is-on = On
startup-is-off = Off
startup-task = Scheduled task
startup-package = App from the Store
startup-admin = Only an administrator can switch this one, and Tasklumen cannot ask for that yet.
startup-in-settings = Apps from the Store are switched in Windows Settings, under Apps, Startup.
startup-is-task = A scheduled task is switched in Task Scheduler.
startup-unknown = Windows did not say whether this one is on.
startup-gone = { $app } is not in the list of Windows any more. Open the page again to see the new list.
startup-refused = { $app } could not be switched. Windows does not allow this.
startup-no-impact = How much it slows the start is not known.
startup-no-publisher = The publisher is not known.
users-title-you = { $name } is using { $size } of memory in { $count ->
    [one] one process
   *[other] { $count } processes
}.
users-title-away = { $name } is signed in but away, and uses { $size } of memory.
users-title-other = { $name } is signed in too, and uses { $size } of memory.
users-title-windows = Windows and services use { $size } of memory in { $count ->
    [one] one process
   *[other] { $count } processes
}.
users-title-alone = Only you are signed in to this PC.
users-session = Session { $id }
users-you = You
users-disconnected = Disconnected
users-windows = Windows and services
users-more = { $count ->
    [one] one more process
   *[other] { $count } more processes
}
users-name = Name
users-signed-in = Signed in
users-cpu = Processor
users-memory = Memory
users-disk = Disk
users-network = Network
users-disconnect = Disconnect
users-sign-out = Sign out
users-later = Disconnecting and signing out come with a later version.
users-no-signin = The sign-in time cannot be read.
users-no-cpu = The processor use cannot be read.
users-no-disk = The disk use cannot be read.
users-no-net = The network use cannot be read.
details-title = { $name }, PID { $pid }, is using { $size } of memory.
details-title-all = { $count } processes are using { $size } of memory.
details-none = No process matches “{ $filter }”.
details-name = Name
details-pid = PID
details-status = Status
details-user = User
details-cpu = Processor
details-memory = Memory, MB
details-cpu-time = Processor time
details-running = Running
details-suspended = Suspended
details-not-responding = Not responding
details-efficiency = Efficiency mode
details-no-user = The user cannot be read.
details-no-cpu = The processor use cannot be read.
value-of = { $value } of { $total }
value-per-second = { $count } per second
value-active = { $pct } busy
value-uptime = { $days } days { $hours } h

## Settings, what the page says about its own file. The second one also stands on Now, above what is said about the history.

settings-unreadable = The settings file cannot be read, so nothing is recorded and nothing can be changed here. Tasklumen goes on trying for a few seconds, and again at its next start.
settings-damaged = The settings file was damaged, so Tasklumen uses the defaults again. The list of apps that are not recorded is empty too.

## Settings, the group History (system-surfaces.md 2.3). A change works at once; there is no "Save".

settings-history = History
settings-keep = Keep a history on this PC
settings-keep-text = Names of apps and what they used. No window titles and no names of files. Nothing is sent.
settings-keep-for = Keep for
# $size: the size of the file, with its unit.
settings-keep-for-text = The file is { $size } now. It is not encrypted: programs that run under your account can read it.
settings-keep-for-no-size = It is not encrypted: programs that run under your account can read it.
settings-days = { $days ->
    [one] { $days } day
   *[other] { $days } days
}
settings-pause = Pause the history
settings-pause-text = Nothing is recorded until then. Look back shows a gap.
settings-pause-hour = 1 hour
settings-pause-tomorrow = Until tomorrow
# { $time } is a time of day, such as 15:32.
settings-paused = The history is paused until { $time }
settings-paused-tomorrow = The history is paused until tomorrow
settings-go-on = Go on
settings-not-recorded = Apps that are not recorded
settings-not-recorded-none = None. What such an app uses goes only into the sum of all other apps, also what it used before.
settings-not-recorded-text = What they use goes only into the sum of all other apps. Their names are kept only in the settings file.
settings-not-recorded-add = Add an app
settings-not-recorded-again = Record again
settings-not-recorded-choose = The apps of the last 30 days
settings-not-recorded-reading = Reading the apps…
settings-not-recorded-nothing = No app has been recorded in the last 30 days.
# { $app } is the name of the app.
ask-not-record = Stop recording { $app }?
ask-not-record-text = What it used so far goes into the sum of all other apps and cannot be shown by itself again, and what Tasklumen found about it is deleted. Its name stays only in the settings.
ask-not-record-button = Stop recording
settings-copy = Save a copy
settings-copy-text = A file for a table or a program. It goes only where you save it.
settings-copy-button = Save
settings-copy-saving = Saving the copy…
# { $file } is the name of the file, without its folder.
settings-copy-saved = Saved as { $file }.
settings-copy-saved-table = Saved as { $file }. A name that ends in .json saves everything, for a program.
settings-copy-empty = Nothing has been recorded yet.
# { $why } is what Windows said.
settings-copy-failed = The copy was not saved: { $why }
settings-delete = Delete history
settings-delete-text = Deleted history cannot be brought back.
settings-delete-off = There is no history while it is off.
settings-deleting = The deletion is still being finished.
settings-deleted = History deleted.
settings-last-hour = Last hour
settings-last-day = Last day
settings-delete-all = Delete all
settings-cancel = Cancel

## The questions before history is deleted. "Cancel" comes first and has the focus, so Enter never deletes.

ask-delete-all = Delete all history?
ask-delete-all-text = { $days ->
    [one] The history of the last day is removed from this PC. It cannot be brought back. Your settings stay.
   *[other] The history of the last { $days } days is removed from this PC. It cannot be brought back. Your settings stay.
}
ask-delete-hour = Delete the history of the last hour?
ask-delete-day = Delete the history of the last 24 hours?
ask-delete-part-text = App history adds up whole days, so every day that this time touches is deleted there completely. Deleted history cannot be brought back. Your settings stay.
ask-delete-button = Delete
ask-turn-off = Turn off the history?
ask-turn-off-text = { $days ->
    [one] The history of the last day is removed from this PC, and from now on nothing is kept. It cannot be brought back.
   *[other] The history of the last { $days } days is removed from this PC, and from now on nothing is kept. It cannot be brought back.
}
ask-turn-off-button = Turn off

## Settings, the group Window, and what the title bar says while the numbers stand still.

settings-window = Window
settings-speed = Update speed
speed-high = High
speed-normal = Normal
speed-low = Low
speed-paused = Paused
# One line each: otherwise the choices move away from the mouse.
settings-speed-high = The numbers change twice a second. Uses more of the processor.
settings-speed-normal = The numbers change every second.
settings-speed-low = The numbers change every 4 seconds. F5 measures at once.
settings-speed-paused = The numbers stand still. F5 measures once.
# { $time } is a time of day with seconds, such as 15:32:08.
speed-paused-at = Paused at { $time }
speed-go-on = Go on
early-paused = Early result. F5 measures again.

## "Record one minute": what the title bar says about it, and the line under the button on Now.

# The short ones stand in a narrow window.
minute-runs = Recording: { $count } of 60 seconds
minute-runs-short = { $count } of 60 s
minute-ready = Recorded: { $count ->
    [one] { $count } second
   *[other] { $count } seconds
}
minute-ready-short = Recorded
minute-saving = Saving the recording…
minute-saving-short = Saving…
minute-saved = Saved as { $file }
minute-saved-short = Saved
# { $why } is what Windows says.
minute-failed = The recording was not saved: { $why }
minute-failed-short = Not saved
minute-stop = Stop
minute-save = Save
minute-save-it = Save the recording
minute-discard = Discard the recording
minute-close = Close
minute-note-runs = Recording, { $count } of 60 seconds. Use the PC as you do when it feels slow, and leave this window open.
minute-note-ready = It is only in this window until you save it. In the file, your apps are called App-A, App-B and so on.
minute-note-saved = Saved as { $file }. Have a look at it before you give it to somebody.
## Settings, the group Tray, and the question at the first close of the window (contracts.md 12.6).

settings-tray = Tray
settings-start = Start with Windows
settings-start-text = When you sign in, only the icon in the tray comes, without a window.
settings-start-refused = Windows did not allow the change, so this is as it was before.
settings-stay = Stay in the tray when the window closes
settings-stay-text = The icon shows how busy the processor is, and lights up when Tasklumen finds what slows the PC down.
settings-stay-on = The icon shows how busy the processor is, and lights up when Tasklumen finds what slows the PC down. Ctrl+Alt+Esc opens the window.
settings-stay-taken = The icon shows how busy the processor is, and lights up when Tasklumen finds what slows the PC down. Another program uses Ctrl+Alt+Esc, so only a click on the icon opens the window.
settings-widget = Floating widget
settings-widget-off = A small window that stays on top and says what slows the PC down.
settings-widget-on = It stays on top. Drag it where you want it; a click opens Tasklumen.

# The group AI assistants. "tl mcp" is a command and stays as it is.
settings-assistants = AI assistants
settings-assistants-now = Let AI assistants ask Tasklumen
settings-assistants-now-text = An assistant that you connect with "tl mcp" can then read the names of your apps and what they use. It can change nothing. Most assistants send what they read to their maker.
settings-assistants-history = Also the history
settings-assistants-history-text = What slowed this PC down before, and which apps used the most then.

# The group Task Manager: whether Ctrl+Shift+Esc opens Tasklumen. Setup changes it, after the
# question of Windows for an administrator. "Ctrl+Alt+Esc" and "Settings > Apps" stay as they are.
settings-task-manager = Task Manager
settings-instead = Open Tasklumen instead
settings-instead-off = Often Ctrl+Alt+Esc is enough, and it changes nothing in Windows.
settings-instead-on = Ctrl+Shift+Esc and the menu of the taskbar open Tasklumen in place of Windows Task Manager.
settings-instead-other = Now { $tool } opens in place of Windows Task Manager.
settings-instead-removed = Windows Task Manager opens again, because something removed the change. Security programs often do that. Ctrl+Alt+Esc needs no change.
settings-instead-portable = This needs the installed version.
settings-instead-running = Setup is changing it. Windows asks for an administrator first.
settings-instead-unchanged = Nothing was changed.
settings-instead-safe-mode = Nothing was changed. Windows is in safe mode.
settings-instead-unusual-path = Nothing was changed. The path of the folder for programs has letters that a scheduled task of Windows cannot use.
settings-instead-path-filter = Nothing was changed. Another tool has changed how Windows starts its Task Manager.
settings-instead-policy = Nothing was changed. Your organisation does not allow you to open a task manager.
settings-instead-app-locker = Nothing was changed. This PC has rules for which programs may run. They could block Tasklumen at any time, and then no task manager would open.
settings-instead-blocked = Nothing was changed. Tasklumen cannot start in place of Windows Task Manager on this PC. A security program or a rule of your organisation may block it.
settings-own = Windows Task Manager
settings-own-text = Opens the Task Manager of Windows, also while Tasklumen opens in its place.
settings-own-open = Open
instead-ask = Open Tasklumen instead of Windows Task Manager?
instead-ask-other = Now { $tool } opens in its place. Tasklumen takes over, and turning this off brings { $tool } back if it is still there.
instead-ask-shortcut = Ctrl+Alt+Esc opens Tasklumen without changing anything in Windows, as long as Tasklumen stays in the tray. If that is enough for you, stop here.
instead-ask-change = If you turn this on, Windows starts Tasklumen instead of its own Task Manager. For that, setup sets one value in the registry and adds two scheduled tasks, which bring Windows Task Manager back if Tasklumen is damaged. Windows Task Manager itself is not changed.
instead-ask-security = Some security programs, such as Kaspersky and Malwarebytes, report or remove this value, because malware uses it too. You can turn it off here at any time. Without Tasklumen, remove Tasklumen in Settings > Apps, or type this in a terminal that runs as administrator: { $command }
instead-ask-go = Turn on

# The group Updates: whether Tasklumen asks GitHub once a day for a new version (PRIVACY.md). "GitHub",
# "Scoop" and "scoop update tasklumen" stay as they are. { $version } is a number such as 0.2.0.
settings-updates = Updates
settings-updates-check = Check once a day for a new version
settings-updates-not-asked = Tasklumen asks nothing until you turn this on. Then it asks GitHub, which sees your IP address, as with any download.
settings-updates-off = Tasklumen asks nothing. Setup from the releases page installs a newer version.
settings-updates-on = Tasklumen asks GitHub once a day, which sees your IP address, as with any download.
settings-updates-no-keys = This version has no keys yet to check a new one with, so it asks nothing. Setup from the releases page installs a newer version.
settings-updates-asking = Asking GitHub for the newest version.
settings-updates-newest = This is the newest version.
settings-updates-newer = Version { $version } is out. Its setup on the releases page installs it over this one.
settings-updates-scoop = Version { $version } is out. Scoop updates this copy: scoop update tasklumen
settings-updates-unverified = The update information could not be verified, so nothing was kept of it.
settings-updates-unconfirmed = Could not confirm that this is the latest version.
settings-updates-unpublished = There is no update information on GitHub right now. Tasklumen asks again later.
settings-updates-unreachable = GitHub could not be reached. Tasklumen asks again later.
settings-updates-now = Check now
settings-updates-here = Version { $version } is out, and this copy can install it.
# The row of a newer version that this copy installs. { $percent } is a whole number from 0 to 100.
settings-update = Version { $version }
settings-update-ready = Install downloads it from GitHub, and setup puts it in place after the approval of Windows. Tasklumen closes for a moment and opens again.
settings-update-ready-app = Install downloads it from GitHub and puts it in place of this copy. Tasklumen closes for a moment and opens again with the new version.
settings-update-downloading = Downloading: { $percent } % is there.
settings-update-setup = Setup is installing it. Windows asks for an administrator first, and the window of setup shows the rest.
settings-update-exchanging = The new files take the place of the old ones, and the new version starts. Its window comes in place of this one.
settings-update-download-failed = The download did not finish, and nothing was changed. Install tries again.
settings-update-damaged = The download did not match the release, also the second time, so it was deleted and nothing was changed.
settings-update-no-setup = The setup of this copy is missing or does not start. Setup from the releases page repairs Tasklumen and installs the new version.
settings-update-not-installed = Setup did not install it, and nothing was changed: its window said why, or nobody approved in Windows.
settings-update-not-exchanged = The new files could not take the place of the old ones, and nothing was changed: the folder may be read-only, the disk full, or a file in use. The releases page has the new version too.
settings-update-not-proven = The new version did not show its data here in time, so its files went again and this version came back. Nothing else was changed.
settings-update-install = Install
settings-update-cancel = Cancel
settings-releases = Releases
settings-releases-text = Every version of Tasklumen with its setup and what changed, on GitHub.
settings-releases-open = Open
settings-crashes = Crash reports
settings-crashes-send = Send a report after a crash
settings-crashes-no-server = This version has no address for crash reports yet. It writes, asks and sends nothing.
settings-crashes-never-text = Nothing is sent. What a crash left on this PC is deleted at the next start.
settings-crashes-ask-text = After a crash, the next start shows the whole report and sends it only if you agree.
settings-crashes-always-text = After a crash, the next start sends the report without a question: the version of Tasklumen, the version of Windows and the place in the code.
settings-crashes-sending = Sending the report…
settings-crashes-sent = The report was sent.
settings-crashes-not-sent = The report could not be sent. It stays on this PC until the next start.
settings-crashes-refused = The server did not take the report, so it was deleted.
settings-crashes-never = Never
settings-crashes-ask = Ask each time
settings-crashes-always = Always
crash-ask = Tasklumen closed unexpectedly. Send a report?
crash-ask-text = This is the whole report. It goes to Solvaris, who make Tasklumen, and holds no names of your apps, your files or people.
crash-ask-send = Send
crash-ask-delete = Do not send
widget-off = Off
widget-small = Small
widget-medium = Medium
widget-large = Large
widget-hide = Hide the widget
ask-stay = Keep Tasklumen in the tray?
ask-stay-text = Its icon shows how busy the processor is, and lights up when Tasklumen finds what slows the PC down. A click on it or Ctrl+Alt+Esc opens this window again. You can change this in Settings.
ask-stay-text-taken = Its icon shows how busy the processor is, and lights up when Tasklumen finds what slows the PC down. A click on it opens this window again. You can change this in Settings.
ask-stay-button = Keep in the tray
ask-stay-quit = Quit

## The menu of the icon in the tray, and what it says when no window opens.

tray-open = Open Tasklumen
tray-windows = Open Windows Task Manager
tray-give-up-admin = Give up admin access
tray-quit = Quit
tray-no-window = The window could not be opened. Windows Task Manager opens instead.

## App history (system-pages.md 2.1): what each app used over whole days. "Approximate" is part of the label, because the time is added up from samples.

history-today = Today
history-clear = Clear history
history-name = Name
history-apps = { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
history-cpu = Processor time, approximate
history-io = Read and written
history-net = Network
history-more = { $count ->
    [0] Other apps and parts of Windows
    [one] { $count } more app or part of Windows
   *[other] { $count } more apps and parts of Windows
}
history-no-net = Network use cannot be read. It needs the Tasklumen service, which was not running while this app was used.
history-net-part = Network use was measured only while the Tasklumen service ran.
history-nothing = { $days ->
    [1] Nothing recorded yet for today.
   *[other] Nothing recorded yet for the last { $days } days.
}
history-off = There is no history while it is off. It can be turned on in Settings.
history-since = Recorded on this PC since { $day } { $month ->
    [1] January
    [2] February
    [3] March
    [4] April
    [5] May
    [6] June
    [7] July
    [8] August
    [9] September
    [10] October
    [11] November
   *[12] December
}. Nothing from before that is known.

## Look back (system-surfaces.md 2.2). <b>...</b> is the number that the title stresses.

look-title-hour = { $count ->
    [0] Nothing slowed your PC down in the last hour.
    [one] Something slowed your PC down <b>once</b> in the last hour.
   *[other] Something slowed your PC down <b>{ $count } times</b> in the last hour.
}
look-title-day = { $count ->
    [0] Nothing slowed your PC down in the last 24 hours.
    [one] Something slowed your PC down <b>once</b> in the last 24 hours.
   *[other] Something slowed your PC down <b>{ $count } times</b> in the last 24 hours.
}
look-title-week = { $count ->
    [0] Nothing slowed your PC down in the last 7 days.
    [one] Something slowed your PC down <b>once</b> in the last 7 days.
   *[other] Something slowed your PC down <b>{ $count } times</b> in the last 7 days.
}
look-title-month = { $count ->
    [0] Nothing slowed your PC down in the last 30 days.
    [one] Something slowed your PC down <b>once</b> in the last 30 days.
   *[other] Something slowed your PC down <b>{ $count } times</b> in the last 30 days.
}
look-off = Look back needs the history.
look-open-settings = Open Settings
look-back = Back
look-yesterday = Yesterday
look-at-yesterday = { $time } yesterday
look-date = { $day } { $month ->
    [1] January
    [2] February
    [3] March
    [4] April
    [5] May
    [6] June
    [7] July
    [8] August
    [9] September
    [10] October
    [11] November
   *[12] December
}
look-seconds = { $seconds } s
look-minutes = { $minutes } min
look-hours = { $minutes ->
    [0] { $hours } h
   *[other] { $hours } h { $minutes } min
}
look-gap-times = { $from } to { $to }
look-gap-off = The PC was off
look-gap-asleep = The PC was asleep
look-gap-paused = The history was paused
look-gap-not-running = Tasklumen was not running
look-gap-unknown = Nothing was measured here
look-said = What Tasklumen said at { $time }
look-when = From { $from } to { $to }, { $length }.
look-show-app = Show { $app } in Processes
look-app-gone = { $app } is not running now.
look-open = Look back
look-range-off = The history is not kept that long.
# For the screen reader: the list, a row of it, and the picture, { $times } being "14:05 yesterday to now".
look-list = What slowed the PC down
look-row = { $time }, { $title }, { $length }
look-row-day = { $day }, { $time }, { $title }, { $length }
look-picture = { $range }. { $times }. { $count ->
    [0] Nothing was above the line.
    [one] Once above the line.
   *[other] { $count } times above the line.
}
look-picture-gap = { $times }, { $words }.
look-picture-at = { $day } { $time }
look-picture-waiting = { $range }. { $times }.

## The command line: `tl history` and `tl ps`.

past-processor = Used the most of the processor, on average
past-memory = Used the most memory, on average
past-nothing = Nothing was recorded in this time.
past-since = Recorded since: { $day } { $time }
past-until = Recorded until: { $day } { $time }
ps-more = { $count ->
    [one] There is 1 more. Add --all to see it.
   *[other] There are { $count } more. Add --all to see them.
}

## Themes, in Settings. The names of the six further themes are names and are not translated.

theme-title = Theme
theme-windows = Same as Windows
theme-light = Light
theme-dark = Dark
theme-accent = Use the accent color of Windows
theme-contrast = A contrast theme of Windows is on. It is used instead of this choice.
theme-replaced = { $count ->
    [one] { $count } color was replaced, because it was hard to read: { $names }
   *[other] { $count } colors were replaced, because they were hard to read: { $names }
}
theme-refused = This file is not a Tasklumen theme.

## For the screen reader only

a11y-head = { $head }. { $text }
a11y-percent = { $value } percent
a11y-kilobytes = { $count ->
    [one] { $value } kilobyte
   *[other] { $value } kilobytes
}
a11y-megabytes = { $count ->
    [one] { $value } megabyte
   *[other] { $value } megabytes
}
a11y-gigabytes = { $count ->
    [one] { $value } gigabyte
   *[other] { $value } gigabytes
}
a11y-kilobits = { $count ->
    [one] { $value } kilobit
   *[other] { $value } kilobits
}
a11y-megabits = { $count ->
    [one] { $value } megabit
   *[other] { $value } megabits
}
a11y-gigabits = { $count ->
    [one] { $value } gigabit
   *[other] { $value } gigabits
}
a11y-per-second = { $value } per second
a11y-hours = { $count ->
    [one] { $count } hour
   *[other] { $count } hours
}
a11y-minutes = { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}
a11y-seconds = { $count ->
    [one] { $count } second
   *[other] { $count } seconds
}
a11y-column = { $app }, { $value }
a11y-column-lit = { $app }, { $value }, named in the sentence
a11y-row-lit = { $name }, named in the sentence
a11y-show-in = { $words }, show in { $page }
a11y-others = All others together, { $value }
a11y-free = Free, { $value }
a11y-reading = { $resource }, { $value }
a11y-reading-of = { $resource }, { $pct }, { $value } of { $total }
a11y-reading-over = { $resource }, { $value }, above its mark of { $limit }
a11y-series = { $title }. Now { $now }, lowest { $low }, highest { $high }.
a11y-series-limit = { $title }. Now { $now }, lowest { $low }, highest { $high }. The mark is at { $limit }.
a11y-series-none = { $title }. No reading in this time.
# In the place of { $now }.
a11y-no-reading = no reading
a11y-hour = The last hour. { $count ->
    [0] No minute was above the line.
    [one] { $count } minute was above the line.
   *[other] { $count } minutes were above the line.
}
a11y-tile = { $app }, { $value } of { $total }
a11y-missing = { $reading } cannot be read, { $why }
a11y-by-app = { $resource } by app
a11y-devices = Devices
a11y-device-lit = { $reading }, reported on the page { $page }
a11y-adapter = { $name }, received { $down }, sent { $up }
a11y-range = Time shown
a11y-core = Core { $core }, now { $now }, highest { $high }
a11y-core-two = Core { $core }, first thread now { $now }, highest { $high }, second thread now { $other }, highest { $other-high }
a11y-thread = Thread { $core }, now { $now }, highest { $high }
a11y-sorted-a = Sorted by { $column }, from A to Z
a11y-sorted = Sorted by { $column }, largest first
a11y-sorted-up = Sorted by { $column }, smallest first

## The names of groups that are parts of Windows
title-shared-host = Service host ({ $count } services)
title-nothing-to-see = (name without visible characters)
title-virtual-machines = Virtual machines

## The command palette (system-pages.md 2.7). { $app } is the name of an app.
palette-field = App, page, command, file or port
palette-esc = Esc
palette-find = Find
palette-apps = Apps and processes
palette-commands = Commands
palette-pages = Pages
palette-history = History
palette-numbers = Numbers
palette-services = Services
palette-last = Last used
palette-find-path = Which app is using this file or folder?
palette-find-port = Which app is using port { $port }?
palette-ask-close = Ask { $app } to close
palette-end = End { $app }…
palette-file = Open the file location of { $app }
palette-ended = Ended
palette-pause-hour = Pause the history for an hour
palette-pause-tomorrow = Pause the history until tomorrow
palette-save-copy = Save a copy of the history
palette-measure = Measure now
palette-pause = Pause the numbers
palette-go-on = Let the numbers go on
# { $text } is what was typed.
palette-nothing = Nothing here is called “{ $text }”.
palette-what = Type the name of an app, a page, a command or a service, a file path or a port number.

## Find (system-pages.md 2.6): which app uses a file, a folder or a port. { $app } is the name of an app, { $server } the name of another computer. <b>...</b> is what the title stresses.
nav-find = Find who is using a file, folder or port
find-open = Find a file or port
find-back = Back to Processes
find-title = Which app is using it?
find-field = A file, a folder or a port number
find-choose-file = Choose file
find-choose-folder = Choose folder
find-wrong = This is not a path or a port number.
find-hint-file = A file or folder
find-hint-file-what = Why a file cannot be deleted, moved or renamed. You can also drag it here.
find-hint-port = A port number
find-hint-port-what = Which app answers on this PC, for example 5173.
find-not-kept = Tasklumen does not keep what you look for.
find-looking = Looking for apps that use it…
find-looking-file = Looking for apps that use this file…
find-looking-folder = Looking for apps that use this folder…
find-looking-port = Looking for the app that uses port { $port }…
find-stop = Stop looking
find-seconds = This takes 3 seconds at most.
find-file = { $app } has this file open.
find-file-many = { $count ->
    [one] <b>{ $count } app</b> has this file open.
   *[other] <b>{ $count } apps</b> have this file open.
}
find-folder = { $app } is using something in this folder.
find-folder-many = { $count ->
    [one] <b>{ $count } app</b> is using something in this folder.
   *[other] <b>{ $count } apps</b> are using something in this folder.
}
find-port = { $app } is using port { $port }.
find-port-many = { $count ->
    [one] <b>{ $count } app</b> is using port { $port }.
   *[other] <b>{ $count } apps</b> are using port { $port }.
}
find-nobody-file = <b>No app</b> has this file open.
find-nobody-folder = <b>No app</b> is using this folder.
# Some processes could not be checked, so nothing is said about all apps.
find-nobody-partial = <b>No app</b> was found.
find-nobody-port = <b>No app</b> is using port { $port }.
find-nobody-port-why = This page keeps looking, so an app that starts using it appears here.
find-port-left = An app closed a connection on it. Windows keeps the port reserved for a few minutes after that.
find-permissions-file = If Windows still refuses to delete or move it, the reason may be the permissions of the file.
find-permissions-folder = If Windows still refuses to delete or move it, the reason may be the permissions of the folder.
find-partial = The list may not be complete.
find-partial-file = Some processes belong to Windows or to another user and could not be checked.
find-partial-folder = Some processes belong to Windows or to another user and could not be checked, and a large folder can need more than 3 seconds.
find-partial-stopped = The search was stopped before its end.
find-only-this-pc = Only the apps on this PC can be seen, not those on the other computer.
find-likely-means = Likely means that Windows lists the file for this app, but the app did not confirm that it needs it.
find-again = Check again
find-location = Open file location
find-location-failed = This place could not be shown.
find-nothing-there = There is nothing at this path.
find-nothing-there-why = It may have been moved, renamed or deleted.
find-denied = Windows does not let Tasklumen look at it.
find-denied-why = It may belong to Windows or to another user.
find-failed = Tasklumen could not look at it.
find-failed-why = Windows reported error { $code }.
find-ports-failed = The ports could not be read.
find-server = This path leads to another computer, <b>{ $server }</b>.
find-server-why = To look there, Windows signs in to { $server } with your name. A server you do not trust could misuse that.
find-server-not-yet = Tasklumen has not contacted it. It also sees only the apps on this PC, not those on { $server }.
find-server-no = Do not look
find-server-yes = Look on { $server }
find-app = App
find-uses = Uses
find-sure = How sure
find-protocol = Protocol
find-here = On this PC
find-there = Other side
find-certain = Certain
find-likely = Likely
find-folder-itself = The folder itself
# { $file } is the first one, { $count } how many more there are.
find-uses-more = { $file } and { $count } more
find-more = and { $count } more
find-rows-more = { $count ->
    [one] { $count } more connection is not shown.
   *[other] { $count } more connections are not shown.
}
find-so-far = { $count } so far
find-entries = { $count ->
    [one] { $count } entry
   *[other] { $count } entries
}
find-state-waiting = Waiting for connections
find-state-connected = Connected
find-state-connecting = Connecting
find-state-closing = Closing
# UDP, which has no connections.
find-state-open = Open
find-no-app = The app cannot be read. It ended before Tasklumen could ask, or it has only just started.
find-no-other-side = There is no other side yet. The app is waiting for a connection.
find-no-other-side-udp = UDP works without a fixed other side.

## The question of the app while setup removes Tasklumen.

uninstall-ask = Delete your settings and the history too?
uninstall-text = They are in { $folder }. A deleted history cannot be brought back. What you keep is there again when you install Tasklumen the next time.
# A copy for one user removes itself: Windows' own buttons Yes, No and Cancel answer it.
uninstall-own-ask = Remove Tasklumen from this PC?
uninstall-own-data = Your settings and the history are in { $folder }. Yes deletes them too, and a deleted history cannot be brought back. No keeps them for the next time you install Tasklumen. Cancel changes nothing.
uninstall-own-running = Tasklumen did not end, so nothing was removed. Open Windows Task Manager to end it?
uninstall-own-in-use = Programs use these files of Tasklumen: { $files }. Nothing else was removed. Close those programs, then remove Tasklumen again.
uninstall-own-program = Tasklumen was removed, but its folder could not be deleted: { $folder }. You can delete it yourself.

## The page Now at the first start.

first-title = One thing to know
first-history = { $days ->
    [one] History is kept on this PC for { $days } day
   *[other] History is kept on this PC for { $days } days
}
first-history-text = Names of apps and what they used. Nothing is sent.
first-off = Turn off
first-settings = All settings
