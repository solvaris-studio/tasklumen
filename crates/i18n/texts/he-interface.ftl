### Tasklumen in Hebrew: the texts of the interface. The same names, marks and values as en-interface.ftl.
### The code adds U+200F before each finished message and U+200E around each value (rules.md 6.1). Do not write them here. One exception: U+200F before the comma in now-hour-event, because a name in Latin letters and a number stand on its two sides.
### An app name always follows a noun ("התוכנה { $app }"), so the verb agrees with the noun. <br/> stands before the noun.
### Form of address: neither male nor female. A button is an infinitive or a noun: "לבקש", "הצגת", "פתיחת".
### A message that is missing here is shown in English. A test lists them.

## Navigation and title bar

nav-now = עכשיו
nav-processes = תהליכים
nav-performance = ביצועים
nav-history = היסטוריית תוכנות
nav-startup = תוכנות בהפעלה
nav-users = משתמשים
nav-details = פרטים
nav-services = שירותים
nav-settings = הגדרות
nav-fold = להציג רק סמלים
nav-unfold = להציג שמות
search = חיפוש תהליכים
search-history = חיפוש תוכנות
search-startup = חיפוש תוכנות בהפעלה
search-users = חיפוש משתמשים
search-services = חיפוש שירותים
search-settings = חיפוש בהגדרות
search-short = חיפוש
search-clear = ניקוי החיפוש
window-minimize = מזעור
window-maximize = הגדלה
window-restore = שחזור
window-close = סגירה

## Resources. The same five words everywhere.

resource-processor = מעבד
resource-memory = זיכרון
resource-disk = דיסק
resource-network = רשת
resource-graphics = גרפיקה

## Now

also = בנוסף:
now-others = כל השאר
now-free = פנוי
now-recommended = מומלץ
now-now = עכשיו
now-ago = { $seconds ->
    [one] לפני שנייה אחת
    [two] לפני שתי שניות
   *[other] לפני { $seconds } שניות
}
now-hour = השעה האחרונה, דקה אחר דקה
now-hour-event = { $time } { $title }‏, { $length }
now-asked = הבקשה נשלחה. ייתכן שהתוכנה { $app } ממתינה לתשובה.
now-closed = התוכנה { $app } נסגרה.
evidence-open = הצגת מה שנמדד
evidence-title = מה נמדד
evidence-reading = מדידה
evidence-value = ערך
evidence-limit = גבול
evidence-held = נמשך



## The pictures on Now: their headings, and the words at a line. line-busy, line-low, line-slow and line-full are in proof.md 11.

chart-speed = המהירות בדקה האחרונה
chart-network = הרשת בדקה האחרונה
chart-network-loss = נתונים שנשלחו שוב בדקה האחרונה
chart-interrupts = אותות מהתקנים בדקה האחרונה
chart-latency = משך כל בקשה בדקה האחרונה
chart-graphics = הכרטיס הגרפי בדקה האחרונה
chart-graphics-memory = זיכרון הגרפיקה
chart-memory-since = הזיכרון של { $app } מאז { $time }
chart-space = מקום פנוי בכונן { $drive }
line-normal-speed = מהירות רגילה
line-interrupts = יותר מדי מכאן ומעלה: { $limit }
line-loss = לא יציב מכאן ומעלה: { $limit }
device-disk = הדיסק { $drive }

## One minute is recorded

now-recording = { $count } מתוך { $total } שניות הוקלטו
now-recording-stop = עצירה
now-recording-show = הצגת ההקלטה
now-recording-save = שמירה כקובץ

## Cooling tips, the page behind the button of throttle-heat

cooling-title = עצות לקירור
cooling-surface = להניח את המחשב על משטח קשיח וישר, כדי שאוויר ייכנס.
cooling-vents = לנקות אבק מפתחי האוורור.
cooling-fan = לבדוק שהמאוורר מסתובב.
cooling-apps = לסגור את התוכנות העסוקות ביותר עד שהמחשב מתקרר.

## Processes

processes-count = { $count ->
    [one] תהליך אחד
    [two] שני תהליכים
   *[other] { $count } תהליכים
}
processes-none = { $count ->
    [one] תהליך אחד משתמש ב־{ $size } של זיכרון.
    [two] שני תהליכים משתמשים ב־{ $size } של זיכרון.
   *[other] { $count } תהליכים משתמשים ב־{ $size } של זיכרון.
}
processes-selected = { $count ->
    [one] התוכנה { $app } משתמשת ב־{ $size } של זיכרון.
    [two] התוכנה { $app } משתמשת ב־{ $size } של זיכרון בשני תהליכים.
   *[other] התוכנה { $app } משתמשת ב־{ $size } של זיכרון ב־{ $count } תהליכים.
}
processes-selected-one = התהליך { $name } (PID { $pid }) משתמש ב־{ $size } של זיכרון.
processes-selected-many = { $count ->
    [two] שתי תוכנות משתמשות יחד ב־{ $size } של זיכרון.
   *[other] { $count } תוכנות משתמשות יחד ב־{ $size } של זיכרון.
}
processes-found = { $count ->
    [0] שום דבר לא מתאים לחיפוש "{ $text }".
    [one] תהליך אחד מתאים לחיפוש "{ $text }".
    [two] שני תהליכים מתאימים לחיפוש "{ $text }".
   *[other] { $count } תהליכים מתאימים לחיפוש "{ $text }".
}
processes-hits = { $hits } מתוך { $total }
processes-show-all = הצגת כל { $count } התהליכים
processes-ask-close = לבקש להיסגר
processes-ask-close-many = { $count ->
    [two] לבקש משתי תוכנות להיסגר
   *[other] לבקש מ־{ $count } תוכנות להיסגר
}
processes-ask-none = אין לה חלון שיכול להיסגר.
processes-ask-not = Tasklumen לא יכול לבקש מהתוכנה הזאת להיסגר.
processes-end = סיום משימה
processes-end-many = { $count ->
    [two] סיום שתי משימות
   *[other] סיום { $count } משימות
}
processes-run = הפעלת משימה חדשה
processes-columns = בחירת עמודות
processes-part-of-windows = חלק מ־Windows
processes-name = שם
processes-group-apps = תוכנות
processes-group-background = ברקע
processes-group-windows = Windows
processes-more = עוד { $count }, כל אחד פחות מ־{ $size }
processes-shared = מנהלי התקנים וזיכרון משותף
role-page = דף
role-extension = תוסף
role-graphics = גרפיקה
role-network = רשת
role-storage = אחסון
role-audio = קול
role-video = וידאו
role-printing = הדפסה
role-crash-reports = דוחות קריסה
role-helper = עזר
processes-state-efficiency = מצב חיסכון
processes-state-paused = מושהה
processes-state-not-responding = לא מגיב
processes-state-update = מתקין עדכון

## The menu of a row, and the question before "End task"

menu-ask-close = לבקש להיסגר
menu-end = סיום משימה
menu-end-tree = סיום המשימה וכל מה שהיא הפעילה
menu-efficiency-on = הפעלת מצב חיסכון
menu-efficiency-off = כיבוי מצב חיסכון
menu-details = הצגת פרטים
menu-file = פתיחת מיקום הקובץ
menu-copy = העתקת שם ו־PID
end-title = לסיים את התוכנה { $app }?
end-title-many = { $count ->
    [two] לסיים שתי משימות?
   *[other] לסיים { $count } משימות?
}
end-text = היא לא תוכל לבקש ממך לשמור. עבודה שלא נשמרה תאבד.
end-text-many = הן לא יוכלו לבקש ממך לשמור. עבודה שלא נשמרה תאבד.
end-text-windows = זה חלק מ־Windows. ייתכן ש־Windows יפסיק לעבוד או יופעל מחדש.
end-cancel = ביטול
end-failed = אי אפשר לסיים את התוכנה { $app }. Windows לא מאפשר זאת.

## A value that cannot be read: a dash, and these words on hover, on focus and for the screen reader

missing-title = אי אפשר לקרוא: { $reading }
missing-not-sampled = במדידה
missing-not-supported = לא זמין במחשב הזה
missing-needs-service = נדרש השירות של Tasklumen
missing-access-denied = Windows לא מאפשר זאת
missing-source-failed = הקריאה נכשלה
missing-paused = מושהה כדי לחסוך בחשמל
missing-partial-title = לפחות { $value }
missing-partial = { $count ->
    [one] אי אפשר לקרוא תהליך אחד: { $reason }
    [two] אי אפשר לקרוא שני תהליכים: { $reason }
   *[other] אי אפשר לקרוא { $count } תהליכים: { $reason }
}

## Performance

range-minute = דקה
range-ten-minutes = 10 דקות
range-hour = שעה
range-day = 24 שעות
performance-stat = הנמוך ביותר { $low }, ממוצע { $mean }, הגבוה ביותר { $high }
performance-busiest = מה הכי פעיל עכשיו
performance-show-processes = הצגה בתהליכים
performance-cores = { $cores } ליבות, שני הליכי משנה בכל אחת
performance-cores-plain = { $cores } ליבות
performance-cores-fast = { $cores } ליבות מהירות
performance-cores-efficient = { $cores } ליבות חסכוניות
performance-cores-note = הקו מעל כל עמודה הוא העומס הגבוה ביותר בדקה האחרונה.
performance-nothing = אין מדידה בזמן הזה
performance-network-service = אפשר להציג איזו תוכנה משתמשת ברשת רק בעזרת השירות של Tasklumen.
performance-wifi = הצגת השם והעוצמה של ה־Wi-Fi
performance-map = מה נמצא בזיכרון
performance-map-rest = עוד { $count }
performance-map-free = פנוי
performance-map-shared = מנהלי התקנים ומשותף
fact-speed = מהירות
fact-base-speed = מהירות בסיס
fact-processes = תהליכים
fact-threads = הליכי משנה
fact-handles = נקודות אחיזה
fact-uptime = זמן פעולה
fact-cache = מטמון L1, L2, L3
fact-temperature = טמפרטורה
fact-available = זמין
fact-cached = במטמון
fact-committed = מוקצה
fact-read-back = נקרא חזרה מהדיסק
fact-paged-pool = מאגר המחולק לעמודים
fact-non-paged-pool = מאגר שאינו מחולק לעמודים
fact-slots = חריצים בשימוש
fact-answer-time = זמן תגובה
fact-free-space = מקום פנוי
fact-type = סוג
fact-read = קריאה
fact-written = כתיבה
fact-in-use = בשימוש
fact-received = התקבל
fact-sent = נשלח
fact-link-speed = מהירות החיבור
fact-adapter = מתאם
fact-ipv4 = כתובת IPv4
fact-ipv6 = כתובת IPv6
fact-graphics-memory = זיכרון גרפיקה
fact-fan = מאוורר
fact-power = חשמל

## What the service of Tasklumen does for an administrator (service.md 6, 7): Start, Stop and Restart of services, and the switches of apps that start for every user. { $name } is the name of a service or of an app.

# { $what } is admin-explain-service or admin-explain-startup.
# { $names } are the names of services.
# { $why } is one of the reasons below.
# The shield in the title bar while an administrator has approved. It cannot be turned off.

value-of = { $value } מתוך { $total }
value-per-second = { $count } בשנייה
value-active = { $pct } עסוק
value-uptime = { $days } ימים ו־{ $hours } שעות

## Settings, the group History (system-surfaces.md 2.3). A change works at once; there is no "Save".

# $size: the size of the file, with its unit.
# { $time } is a time of day, such as 15:32.
# { $app } is the name of the app.
# { $file } is the name of the file, without its folder.
# { $why } is what Windows said.


## Settings, the group Window, and what the title bar says while the numbers stand still.

# One line each: otherwise the choices move away from the mouse.
# { $time } is a time of day with seconds, such as 15:32:08.

## "Record one minute": what the title bar says about it, and the line under the button on Now.

# The short ones stand in a narrow window.
# { $why } is what Windows says.
## Settings, the group Tray, and the question at the first close of the window (contracts.md 12.6).

# The group AI assistants. "tl mcp" is a command and stays as it is.

# The group Task Manager: whether Ctrl+Shift+Esc opens Tasklumen. Setup changes it, after the
# question of Windows for an administrator. "Ctrl+Alt+Esc" and "Settings > Apps" stay as they are.

# The group Updates: whether Tasklumen asks GitHub once a day for a new version (PRIVACY.md). "GitHub",
# "Scoop" and "scoop update tasklumen" stay as they are. { $version } is a number such as 0.2.0.
# The row of a newer version that this copy installs. { $percent } is a whole number from 0 to 100.





## Themes, in Settings. The names of the six further themes are names and are not translated.

theme-title = ערכת נושא
theme-windows = כמו ב־Windows
theme-light = בהיר
theme-dark = כהה
theme-accent = שימוש בצבע ההדגשה של Windows
theme-contrast = ערכת ניגודיות של Windows פעילה, ולכן היא באה במקום הבחירה הזאת.
theme-replaced = { $count ->
    [one] צבע אחד הוחלף, כי היה קשה לקרוא אותו: { $names }
    [two] שני צבעים הוחלפו, כי היה קשה לקרוא אותם: { $names }
   *[other] { $count } צבעים הוחלפו, כי היה קשה לקרוא אותם: { $names }
}
theme-refused = הקובץ הזה הוא לא ערכת נושא של Tasklumen.

## For the screen reader only

a11y-column = { $app }, { $value }
a11y-column-lit = { $app }, { $value }, מוזכרת במשפט
a11y-others = כל השאר יחד, { $value }
a11y-free = פנוי, { $value }
a11y-reading = { $resource }, { $value }
a11y-reading-of = { $resource }, { $pct }, { $value } מתוך { $total }
a11y-reading-over = { $resource }, { $value }, מעל הסימון של { $limit }
a11y-series = { $title }. עכשיו { $now }, הנמוך ביותר { $low }, הגבוה ביותר { $high }.
a11y-series-limit = { $title }. עכשיו { $now }, הנמוך ביותר { $low }, הגבוה ביותר { $high }. הסימון ב־{ $limit }.
a11y-hour = { $count ->
    [0] השעה האחרונה. אף דקה לא הייתה מעל הקו.
    [one] השעה האחרונה. דקה אחת הייתה מעל הקו.
    [two] השעה האחרונה. שתי דקות היו מעל הקו.
   *[other] השעה האחרונה. { $count } דקות היו מעל הקו.
}
a11y-tile = { $app }, { $value } מתוך { $total }
a11y-sorted = ממוין לפי { $column }, הגדול קודם
a11y-sorted-up = ממוין לפי { $column }, הקטן קודם


## The command palette (system-pages.md 2.7). { $app } is the name of an app.
# { $text } is what was typed.

## Find (system-pages.md 2.6): which app uses a file, a folder or a port. { $app } is the name of an app, { $server } the name of another computer. <b>...</b> is what the title stresses.
# Some processes could not be checked, so nothing is said about all apps.
# { $file } is the first one, { $count } how many more there are.
# UDP, which has no connections.

## The question of the app while setup removes Tasklumen.

# A copy for one user removes itself: Windows' own buttons Yes, No and Cancel answer it.

