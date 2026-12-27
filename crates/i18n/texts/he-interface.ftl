### Tasklumen in Hebrew: the texts of the interface. The same names, marks and values as en-interface.ftl.
### The code adds U+200F before each finished message and U+200E around each value (rules.md 6.1). Do not write them here. One exception: U+200F before the comma in now-hour-event, because a name in Latin letters and a number stand on its two sides.
### An app name always follows a noun ("התוכנה { $app }"), so the verb agrees with the noun. <br/> stands before the noun.
### Form of address: neither male nor female. A button is an infinitive or a noun: "לבקש", "הצגת", "פתיחת".
### A message that is missing here is shown in English. A test makes sure that none is.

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
# The demo in a browser. The second stands after "was not saved:", as the reason.
demo-opens-window = זו הדגמה. במחשב אמיתי נפתח כאן חלון אחר.
demo-saves-nothing = ההדגמה לא שומרת קבצים.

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
evidence-seconds = { $count } שנ׳
evidence-minutes = { $count } דק׳
evidence-hours = { $count } שע׳

## The readings in this table.

evidence-processor = מעבד
evidence-interrupts = אותות מהחומרה
evidence-one-part = חלק אחד של המעבד
evidence-speed = מהירות המעבד
evidence-free = זיכרון פנוי
evidence-paging = קריאת זיכרון מהדיסק
evidence-taken = זיכרון, כולל החלק בדיסק
evidence-grown = גידול הזיכרון
evidence-disk = דיסק
evidence-latency = משך כל בקשה
evidence-space = מקום פנוי
evidence-graphics = כרטיס גרפי
evidence-graphics-memory = זיכרון גרפיקה
evidence-down = קבלה
evidence-up = שליחה
evidence-resent = נתונים שנשלחו שוב
evidence-work = החלק של התוכנה במעבד
evidence-work-disk = החלק של התוכנה בקריאה ובכתיבה
evidence-opening = תוכנות שנפתחות
evidence-hung = לא מגיב

## The same, where Windows said it. They have no value and no limit.

evidence-offline = אין חיבור לאינטרנט
evidence-restart = Windows ממתין להפעלה מחדש
evidence-update = Windows מתקין עדכונים
evidence-scan = אבטחת Windows סורקת
evidence-warned = Windows הזהיר: הזיכרון נמוך
evidence-slowed = Windows דיווח: המחשב מאט את עצמו
evidence-heat = Windows דיווח: המחשב חם

## The pictures on Now: their headings, and the words at a line. line-busy, line-low, line-slow and line-full are in proof.md 11.

chart-speed = המהירות בדקה האחרונה
chart-network = הרשת בדקה האחרונה
chart-network-loss = נתונים שנשלחו שוב בדקה האחרונה
chart-interrupts = אותות מהתקנים בדקה האחרונה
chart-latency = משך כל בקשה בדקה האחרונה
chart-graphics = הכרטיס הגרפי בדקה האחרונה
chart-graphics-memory = זיכרון הגרפיקה
chart-memory-over = הזיכרון של { $app } לאורך { $time }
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
end-title-one = לסיים את התהליך { $app } (PID { $pid })?
end-title-many = { $count ->
    [two] לסיים שתי משימות?
   *[other] לסיים { $count } משימות?
}
end-text = היא לא תוכל לבקש ממך לשמור. עבודה שלא נשמרה תאבד.
end-text-many = הן לא יוכלו לבקש ממך לשמור. עבודה שלא נשמרה תאבד.
end-text-started = { $count ->
    [two] יסתיים גם כל מה שהיא הפעילה, שני תהליכים בסך הכול. הם לא יוכלו לבקש ממך לשמור. עבודה שלא נשמרה בהם תאבד.
   *[other] יסתיים גם כל מה שהיא הפעילה, { $count } תהליכים בסך הכול. הם לא יוכלו לבקש ממך לשמור. עבודה שלא נשמרה בהם תאבד.
}
end-text-windows = זה חלק מ־Windows. ייתכן ש־Windows יפסיק לעבוד או יופעל מחדש.
end-cancel = ביטול
end-failed = אי אפשר לסיים את התוכנה { $app }. Windows לא מאפשר זאת.
efficiency-failed = אי אפשר לשנות את מצב החיסכון של התוכנה { $app }. Windows לא מאפשר זאת.
file-failed = אי אפשר להציג את הקובץ של התוכנה { $app }.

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
range-later = טווחים ארוכים יותר יגיעו עם ההיסטוריה של 30 הימים האחרונים.
performance-stat = הנמוך ביותר { $low }, ממוצע { $mean }, הגבוה ביותר { $high }
performance-busiest = מה הכי פעיל עכשיו
performance-show-processes = הצגה בתהליכים
performance-cores = { $cores } ליבות, שני הליכי משנה בכל אחת
performance-cores-plain = { $cores } ליבות
performance-cores-fast = { $cores } ליבות מהירות
performance-cores-efficient = { $cores } ליבות חסכוניות
performance-cores-note = הקו מעל כל עמודה הוא העומס הגבוה ביותר בדקה האחרונה.
performance-nothing = אין מדידה בזמן הזה
performance-minute = { $name } בדקה האחרונה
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

services-title = { $running } מתוך { $count } שירותים פועלים.
services-is-running = השירות { $name } פועל.
services-is-stopped = השירות { $name } עצור.
services-is-starting = השירות { $name } עולה.
services-is-stopping = השירות { $name } בתהליך עצירה.
services-is-paused = השירות { $name } מושהה.
services-count = { $count ->
    [one] שירות אחד
    [two] שני שירותים
   *[other] { $count } שירותים
}
services-name = שם
services-what = מה הוא עושה
services-state = מצב
services-starts = הפעלה
services-pid = PID
services-start = הפעלה
services-stop = עצירה
services-restart = הפעלה מחדש
services-reading = קוראים את השירותים…
services-failed = אי אפשר לקרוא את השירותים.
services-unchanged = שום דבר לא השתנה במחשב הזה.
services-no-pid = אין PID. השירות הזה לא פועל.
services-no-description = אין תיאור. היצרן של השירות הזה לא כתב תיאור.
service-running = פועל
service-stopped = עצור
service-starting = עולה…
service-stopping = נעצר…
service-paused = מושהה
service-pausing = בהשהיה…
service-resuming = חוזר לפעול…
service-start-automatic = אוטומטית
service-start-delayed = אוטומטית, באיחור
service-start-manual = כשצריך
service-start-disabled = כבוי

## What the service of Tasklumen does for an administrator (service.md 6, 7): Start, Stop and Restart of services, and the switches of apps that start for every user. { $name } is the name of a service or of an app.

admin-explain-title = לבקש מ־Windows הרשאות מנהל?
# { $what } is admin-explain-service or admin-explain-startup.
admin-explain-text = { $what } Windows שואל עכשיו, ופעם אחת מספיקה עד ש־Tasklumen נסגר. כל עוד הרשאות המנהל פעילות, תוכנות אחרות שרצות בחשבון שלך יכולות להשתמש בהן דרך Tasklumen: בסיום אפשר לוותר עליהן במגן שבשורת הכותרת או בתפריט של הסמל. לפני כל שינוי מוצג מה ישתנה.
admin-explain-go = לשאול את Windows
admin-explain-service = הפעלה ועצירה של שירותים דורשות הרשאות מנהל.
admin-explain-startup = שינוי של תוכנה שנפתחת לכל המשתמשים דורש הרשאות מנהל.
admin-go-start = הפעלה
admin-go-stop = עצירה
admin-go-restart = הפעלה מחדש
admin-go-enable = הפעלה
admin-go-disable = כיבוי
admin-title-start = להפעיל את { $name }?
admin-title-stop = לעצור את { $name }?
admin-title-restart = להפעיל מחדש את { $name }?
admin-title-enable = להפעיל את { $name } עם Windows?
admin-title-disable = להפסיק להפעיל את { $name } עם Windows?
admin-text-start = Windows מפעיל גם את השירותים שהוא צריך.
admin-text-stop = תוכנות שמשתמשות בו עלולות להפסיק לעבוד עד שיפעל שוב.
admin-text-restart = תוכנות שמשתמשות בו עלולות להפסיק לעבוד לרגע.
admin-text-enable = ההפעלה תהיה בכל כניסה של כל משתמש.
admin-text-disable = כבר לא תהיה הפעלה בכניסה של משתמש. ההתקנה עצמה נשארת.
# { $names } are the names of services.
admin-also-start = { $count ->
    [one] שירות נוסף אחד מופעל איתו: { $names }.
    [two] שני שירותים נוספים מופעלים איתו: { $names }.
   *[other] עוד { $count } שירותים מופעלים איתו: { $names }.
}
admin-also-stop = { $count ->
    [one] שירות אחד צריך אותו ונעצר קודם: { $names }.
    [two] שני שירותים צריכים אותו ונעצרים קודם: { $names }.
   *[other] { $count } שירותים צריכים אותו ונעצרים קודם: { $names }.
}
admin-also-restart = { $count ->
    [one] שירות אחד צריך אותו. הוא נעצר קודם ומופעל שוב אחר כך: { $names }.
    [two] שני שירותים צריכים אותו. הם נעצרים קודם ומופעלים שוב אחר כך: { $names }.
   *[other] { $count } שירותים צריכים אותו. הם נעצרים קודם ומופעלים שוב אחר כך: { $names }.
}
admin-names-more = { $names } ועוד { $count }
admin-asking = שואלים את השירות של Tasklumen…
admin-approving = ממתינים שמנהל יענה לשאלה של Windows…
admin-acting-start = מפעילים את { $name }…
admin-acting-stop = עוצרים את { $name }…
admin-acting-restart = מפעילים מחדש את { $name }…
admin-acting-enable = מגדירים את { $name } להיפתח עם Windows…
admin-acting-disable = מגדירים את { $name } לא להיפתח עם Windows…
admin-done-start = ההפעלה של { $name } הצליחה.
admin-done-stop = העצירה של { $name } הצליחה.
admin-done-restart = ההפעלה מחדש של { $name } הצליחה.
admin-done-enable = ההפעלה של { $name } עם Windows חזרה.
admin-done-disable = ההפעלה של { $name } עם Windows הופסקה.
admin-done-start-more = { $count ->
    [one] ההפעלה של { $name } ושל שירות נוסף הצליחה.
    [two] ההפעלה של { $name } ושל שני שירותים נוספים הצליחה.
   *[other] ההפעלה של { $name } ושל עוד { $count } שירותים הצליחה.
}
admin-done-stop-more = { $count ->
    [one] העצירה של { $name } ושל שירות אחד שצריך אותו הצליחה.
    [two] העצירה של { $name } ושל שני שירותים שצריכים אותו הצליחה.
   *[other] העצירה של { $name } ושל { $count } שירותים שצריכים אותו הצליחה.
}
admin-done-restart-more = { $count ->
    [one] ההפעלה מחדש של { $name } ושל שירות אחד שצריך אותו הצליחה.
    [two] ההפעלה מחדש של { $name } ושל שני שירותים שצריכים אותו הצליחה.
   *[other] ההפעלה מחדש של { $name } ושל { $count } שירותים שצריכים אותו הצליחה.
}
# { $why } is one of the reasons below.
admin-not-start = ההפעלה של { $name } לא הצליחה. { $why }
admin-not-stop = העצירה של { $name } לא הצליחה. { $why }
admin-not-restart = ההפעלה מחדש של { $name } לא הצליחה. { $why }
admin-not-enable = אי אפשר היה להגדיר את { $name } להיפתח עם Windows. { $why }
admin-not-disable = אי אפשר היה להפסיק את ההפעלה של { $name } עם Windows. { $why }
admin-why-error = Windows ענה בשגיאה { $code }.
admin-why-slow = זה לא הסתיים תוך 30 שניות.
admin-why-critical = Windows מפסיק לעבוד בלעדיו.
admin-why-protected = Windows מגן עליו.
admin-why-core = זה חלק מרכזי של Windows.
admin-why-security = הוא מגן על המחשב הזה. אפשר לכבות אותו רק בתוכנה שלו.
admin-why-self = הוא שייך ל־Tasklumen.
admin-why-hosts = שירותים אחרים רצים בתהליך שלו.
admin-why-too-many = יותר מדי שירותים צריכים אותו.
admin-why-gone = הוא כבר לא קיים.
admin-why-changed = משהו השתנה בינתיים. כדאי לבדוק את הרשימה ולנסות שוב.
admin-why-acl = Windows לא מאפשר זאת, גם לא למנהל.
admin-why-unchecked = Tasklumen לא הצליח לבדוק אותו, ולכן לא נוגע בו.
admin-refused = Tasklumen לא נוגע ב־{ $name }. { $why }
admin-not-approved = שום דבר לא השתנה: אף מנהל לא אישר.
admin-missing-installed = זה דורש הרשאות מנהל, דרך השירות של Tasklumen, שאין במחשב הזה.
admin-missing-copy = זה דורש הרשאות מנהל, ורק העותק של Tasklumen שהותקן ב־setup יכול לבקש אותן. העותק הזה לא יכול.
admin-no-answer = השירות של Tasklumen לא ענה. שום דבר לא השתנה.
admin-grant-ended = האישור של המנהל הסתיים. שום דבר לא השתנה.
admin-expired = השאלה הייתה פתוחה יותר מדקה. שום דבר לא השתנה.
admin-lost = החיבור לשירות של Tasklumen נותק באמצע העבודה. הרשימה מציגה מה פועל עכשיו.
# The shield in the title bar while an administrator has approved. It cannot be turned off.
admin-shield = מנהל
admin-give-up = ויתור
admin-shield-tip = Tasklumen יכול לפעול כמנהל עד שייסגר. "ויתור" מסיים את זה עכשיו.
admin-tray = יכול לפעול כמנהל עד שייסגר

startup-title = { $count ->
    [0] אף תוכנה לא נפתחת עם Windows.
    [one] תוכנה אחת נפתחת עם Windows.
    [two] שתי תוכנות נפתחות עם Windows.
   *[other] { $count } תוכנות נפתחות עם Windows.
}
startup-count = { $count ->
    [one] רשומה אחת
    [two] שתי רשומות
   *[other] { $count } רשומות
}
startup-reading = קוראים את התוכנות שנפתחות עם Windows…
startup-failed = אי אפשר לקרוא את התוכנות שנפתחות עם Windows.
startup-nothing = אף תוכנה לא נפתחת עם Windows.
startup-on = לפתוח עם Windows
startup-off = לא לפתוח
startup-starts-with = התוכנה { $app } נפתחת עם Windows
startup-asks = Windows יבקש אישור
startup-name = שם
startup-impact = מאט את ההפעלה
startup-publisher = מפרסם
startup-starts = הפעלה
startup-high = גבוה
startup-medium = בינוני
startup-low = נמוך
startup-is-on = פועל
startup-is-off = כבוי
startup-task = משימה מתוזמנת
startup-package = אפליקציה מ־Microsoft Store
startup-admin = רק מנהל יכול לשנות את זה, ו־Tasklumen עוד לא יכול לבקש זאת.
startup-in-settings = אפליקציות מ־Microsoft Store משנים בהגדרות של Windows, תחת אפליקציות > הפעלה.
startup-is-task = משימה מתוזמנת משנים במתזמן המשימות.
startup-unknown = Windows לא אמר אם זה פועל.
startup-gone = התוכנה { $app } כבר לא ברשימה של Windows. כדי לראות את הרשימה החדשה, אפשר לפתוח את הדף שוב.
startup-refused = אי אפשר לשנות את התוכנה { $app }. Windows לא מאפשר זאת.
startup-no-impact = לא ידוע כמה זה מאט את ההפעלה.
startup-no-publisher = המפרסם לא ידוע.
users-title-you = החשבון { $name } משתמש ב־{ $size } של זיכרון { $count ->
    [one] בתהליך אחד
    [two] בשני תהליכים
   *[other] ב־{ $count } תהליכים
}.
users-title-away = החשבון { $name } מחובר אבל לא פעיל, ומשתמש ב־{ $size } של זיכרון.
users-title-other = גם החשבון { $name } מחובר, ומשתמש ב־{ $size } של זיכרון.
users-title-windows = Windows והשירותים משתמשים ב־{ $size } של זיכרון { $count ->
    [one] בתהליך אחד
    [two] בשני תהליכים
   *[other] ב־{ $count } תהליכים
}.
users-title-alone = אין חשבון אחר שמחובר למחשב הזה.
users-session = סשן { $id }
users-you = החשבון שלך
users-disconnected = מנותק
users-windows = Windows ושירותים
users-more = { $count ->
    [one] עוד תהליך אחד
    [two] עוד שני תהליכים
   *[other] עוד { $count } תהליכים
}
users-name = שם
users-signed-in = זמן כניסה
users-cpu = מעבד
users-memory = זיכרון
users-disk = דיסק
users-network = רשת
users-disconnect = ניתוק
users-sign-out = יציאה
users-later = ניתוק ויציאה יגיעו בגרסה מאוחרת יותר.
users-no-signin = אי אפשר לקרוא את זמן הכניסה.
users-no-cpu = אי אפשר לקרוא את השימוש במעבד.
users-no-disk = אי אפשר לקרוא את השימוש בדיסק.
users-no-net = אי אפשר לקרוא את השימוש ברשת.
details-title = התהליך { $name }, PID { $pid }, משתמש ב־{ $size } של זיכרון.
details-title-all = { $count } תהליכים משתמשים ב־{ $size } של זיכרון.
details-none = אף תהליך לא מתאים ל־"{ $filter }".
details-name = שם
details-pid = PID
details-status = מצב
details-user = משתמש
details-cpu = מעבד
details-memory = זיכרון, MB
details-cpu-time = זמן מעבד
details-running = פועל
details-suspended = מושהה
details-not-responding = לא מגיב
details-efficiency = מצב חיסכון
details-no-user = אי אפשר לקרוא את המשתמש.
details-no-cpu = אי אפשר לקרוא את השימוש במעבד.
value-of = { $value } מתוך { $total }
value-per-second = { $count } בשנייה
value-active = { $pct } עסוק
value-uptime = { $days } ימים ו־{ $hours } שעות

## Settings, what the page says about its own file. The second one also stands on Now, above what is said about the history.

settings-unreadable = אי אפשר לקרוא את קובץ ההגדרות, ולכן שום דבר לא נרשם ואי אפשר לשנות כאן כלום. Tasklumen ממשיך לנסות כמה שניות, ומנסה שוב בהפעלה הבאה.
settings-damaged = קובץ ההגדרות היה פגום, ולכן Tasklumen חזר להגדרות ברירת המחדל. גם רשימת התוכנות שלא נרשמות ריקה.

## Settings, the group History (system-surfaces.md 2.3). A change works at once; there is no "Save".

settings-history = היסטוריה
settings-keep = שמירת היסטוריה במחשב הזה
settings-keep-text = שמות של תוכנות ומה הן צרכו. בלי כותרות של חלונות ובלי שמות של קבצים. שום דבר לא נשלח.
settings-keep-for = משך השמירה
# $size: the size of the file, with its unit.
settings-keep-for-text = הקובץ תופס עכשיו { $size }. הוא לא מוצפן: תוכנות שרצות בחשבון שלך יכולות לקרוא אותו.
settings-keep-for-no-size = הקובץ לא מוצפן: תוכנות שרצות בחשבון שלך יכולות לקרוא אותו.
settings-days = { $days ->
    [one] יום אחד
    [two] יומיים
   *[other] { $days } ימים
}
settings-pause = השהיית ההיסטוריה
settings-pause-text = עד אז שום דבר לא נרשם. במבט לאחור יופיע פער.
settings-pause-hour = שעה אחת
settings-pause-tomorrow = עד מחר
# { $time } is a time of day, such as 15:32.
settings-paused = ההיסטוריה מושהית עד { $time }
settings-paused-tomorrow = ההיסטוריה מושהית עד מחר
settings-go-on = להמשיך
settings-not-recorded = תוכנות שלא נרשמות
settings-not-recorded-none = אין. מה שתוכנה כזאת צורכת נכנס רק לסכום של כל שאר התוכנות, גם מה שהיא צרכה קודם.
settings-not-recorded-text = מה שהן צורכות נכנס רק לסכום של כל שאר התוכנות. השמות שלהן נשמרים רק בקובץ ההגדרות.
settings-not-recorded-add = הוספת תוכנה
settings-not-recorded-again = לרשום שוב
settings-not-recorded-choose = התוכנות של 30 הימים האחרונים
settings-not-recorded-reading = קוראים את התוכנות…
settings-not-recorded-nothing = אף תוכנה לא נרשמה ב־30 הימים האחרונים.
# { $app } is the name of the app.
ask-not-record = להפסיק לרשום את התוכנה { $app }?
ask-not-record-text = מה שהיא צרכה עד עכשיו נכנס לסכום של כל שאר התוכנות ואי אפשר יהיה להציג אותו שוב בנפרד, ומה ש־Tasklumen מצא עליה נמחק. השם שלה נשאר רק בהגדרות.
ask-not-record-button = להפסיק לרשום
settings-copy = שמירת עותק
settings-copy-text = קובץ לטבלה או לתוכנה. הוא נשמר רק במקום שבוחרים.
settings-copy-button = שמירה
settings-copy-saving = שומרים את העותק…
# { $file } is the name of the file, without its folder.
settings-copy-saved = נשמר בשם { $file }.
settings-copy-saved-table = נשמר בשם { $file }. שם שמסתיים ב־.json שומר הכול, בשביל תוכנה.
settings-copy-empty = עוד לא נרשם שום דבר.
# { $why } is what Windows said.
settings-copy-failed = העותק לא נשמר: { $why }
settings-delete = מחיקת ההיסטוריה
settings-delete-text = אי אפשר לשחזר היסטוריה שנמחקה.
settings-delete-off = אין היסטוריה כשהיא כבויה.
settings-deleting = המחיקה עוד לא הסתיימה.
settings-deleted = ההיסטוריה נמחקה.
settings-last-hour = השעה האחרונה
settings-last-day = היום האחרון
settings-delete-all = מחיקת הכול
settings-cancel = ביטול

## The questions before history is deleted. "Cancel" comes first and has the focus, so Enter never deletes.

ask-delete-all = למחוק את כל ההיסטוריה?
ask-delete-all-text = { $days ->
    [one] ההיסטוריה של היום האחרון תימחק מהמחשב הזה. אי אפשר יהיה לשחזר אותה. ההגדרות שלך נשארות.
    [two] ההיסטוריה של היומיים האחרונים תימחק מהמחשב הזה. אי אפשר יהיה לשחזר אותה. ההגדרות שלך נשארות.
   *[other] ההיסטוריה של { $days } הימים האחרונים תימחק מהמחשב הזה. אי אפשר יהיה לשחזר אותה. ההגדרות שלך נשארות.
}
ask-delete-hour = למחוק את ההיסטוריה של השעה האחרונה?
ask-delete-day = למחוק את ההיסטוריה של 24 השעות האחרונות?
ask-delete-part-text = הדף "היסטוריית תוכנות" מסכם ימים שלמים, ולכן כל יום שהזמן הזה נוגע בו יימחק שם לגמרי. אי אפשר לשחזר היסטוריה שנמחקה. ההגדרות שלך נשארות.
ask-delete-button = מחיקה
ask-turn-off = לכבות את ההיסטוריה?
ask-turn-off-text = { $days ->
    [one] ההיסטוריה של היום האחרון תימחק מהמחשב הזה, ומעכשיו שום דבר לא יישמר. אי אפשר יהיה לשחזר אותה.
    [two] ההיסטוריה של היומיים האחרונים תימחק מהמחשב הזה, ומעכשיו שום דבר לא יישמר. אי אפשר יהיה לשחזר אותה.
   *[other] ההיסטוריה של { $days } הימים האחרונים תימחק מהמחשב הזה, ומעכשיו שום דבר לא יישמר. אי אפשר יהיה לשחזר אותה.
}
ask-turn-off-button = כיבוי

## Settings, the group Window, and what the title bar says while the numbers stand still.

settings-window = חלון
settings-speed = מהירות העדכון
speed-high = גבוהה
speed-normal = רגילה
speed-low = נמוכה
speed-paused = מושהית
# One line each: otherwise the choices move away from the mouse.
settings-speed-high = המספרים מתעדכנים פעמיים בשנייה. צורך יותר מהמעבד.
settings-speed-normal = המספרים מתעדכנים כל שנייה.
settings-speed-low = המספרים מתעדכנים כל 4 שניות. F5 מודד מיד.
settings-speed-paused = המספרים לא זזים. F5 מודד פעם אחת.
# { $time } is a time of day with seconds, such as 15:32:08.
speed-paused-at = הושהה ב־{ $time }
speed-go-on = להמשיך
early-paused = תוצאה ראשונית. F5 מודד שוב.

## "Record one minute": what the title bar says about it, and the line under the button on Now.

# The short ones stand in a narrow window.
minute-runs = מקליטים: { $count } מתוך 60 שניות
minute-runs-short = { $count } מתוך 60 שנ׳
minute-ready = משך ההקלטה: { $count ->
    [one] שנייה אחת
    [two] שתי שניות
   *[other] { $count } שניות
}
minute-ready-short = הוקלט
minute-saving = שומרים את ההקלטה…
minute-saving-short = שומרים…
minute-saved = נשמרה בשם { $file }
minute-saved-short = נשמרה
# { $why } is what Windows says.
minute-failed = ההקלטה לא נשמרה: { $why }
minute-failed-short = לא נשמרה
minute-stop = עצירה
minute-save = שמירה
minute-save-it = שמירת ההקלטה
minute-discard = ביטול ההקלטה
minute-close = סגירה
minute-note-runs = מקליטים, { $count } מתוך 60 שניות. אפשר להשתמש במחשב כמו כשהוא מרגיש איטי, ולהשאיר את החלון הזה פתוח.
minute-note-ready = ההקלטה נמצאת רק בחלון הזה עד ששומרים אותה. בקובץ, התוכנות שלך נקראות App-A, App-B וכן הלאה.
minute-note-saved = נשמרה בשם { $file }. כדאי לעבור עליה לפני שנותנים אותה למישהו.
## Settings, the group Tray, and the question at the first close of the window (contracts.md 12.6).

settings-tray = מגש המערכת
settings-start = פתיחה עם Windows
settings-start-text = בכניסה ל־Windows מופיע רק הסמל במגש, בלי חלון.
settings-start-refused = Windows לא איפשר את השינוי, ולכן הכול נשאר כמו קודם.
settings-stay = להישאר במגש כשהחלון נסגר
settings-stay-text = הסמל מראה כמה המעבד עסוק, ונדלק כש־Tasklumen מוצא מה מאט את המחשב.
settings-stay-on = הסמל מראה כמה המעבד עסוק, ונדלק כש־Tasklumen מוצא מה מאט את המחשב. Ctrl+Alt+Esc פותח את החלון.
settings-stay-taken = הסמל מראה כמה המעבד עסוק, ונדלק כש־Tasklumen מוצא מה מאט את המחשב. תוכנה אחרת משתמשת ב־Ctrl+Alt+Esc, ולכן רק לחיצה על הסמל פותחת את החלון.
settings-widget = ווידג'ט צף
settings-widget-off = חלון קטן שנשאר מעל הכול ואומר מה מאט את המחשב.
settings-widget-on = הוא נשאר מעל הכול. אפשר לגרור אותו לאן שרוצים, ולחיצה עליו פותחת את Tasklumen.

# The group AI assistants. "tl mcp" is a command and stays as it is.
settings-assistants = עוזרי AI
settings-assistants-now = לאפשר לעוזרי AI לשאול את Tasklumen
settings-assistants-now-text = עוזר שמחברים עם "tl mcp" יוכל אז לקרוא את שמות התוכנות שלך ומה הן צורכות. הוא לא יכול לשנות שום דבר. רוב העוזרים שולחים את מה שהם קוראים ליצרן שלהם.
settings-assistants-history = גם ההיסטוריה
settings-assistants-history-text = מה האט את המחשב הזה בעבר, ואילו תוכנות צרכו הכי הרבה אז.

# The group Task Manager: whether Ctrl+Shift+Esc opens Tasklumen. Setup changes it, after the
# question of Windows for an administrator. "Ctrl+Alt+Esc" and "Settings > Apps" stay as they are.
settings-task-manager = מנהל המשימות
settings-instead = לפתוח את Tasklumen במקומו
settings-instead-off = לרוב Ctrl+Alt+Esc מספיק, והוא לא משנה שום דבר ב־Windows.
settings-instead-on = Ctrl+Shift+Esc והתפריט של שורת המשימות פותחים את Tasklumen במקום מנהל המשימות של Windows.
settings-instead-other = עכשיו התוכנה { $tool } נפתחת במקום מנהל המשימות של Windows.
settings-instead-removed = מנהל המשימות של Windows נפתח שוב, כי משהו הסיר את השינוי. תוכנות אבטחה עושות את זה לעתים קרובות. Ctrl+Alt+Esc לא צריך שום שינוי.
settings-instead-portable = זה דורש את הגרסה המותקנת.
settings-instead-running = ה־setup משנה את זה. Windows מבקש קודם הרשאות מנהל.
settings-instead-unchanged = שום דבר לא השתנה.
settings-instead-safe-mode = שום דבר לא השתנה. Windows במצב בטוח.
settings-instead-unusual-path = שום דבר לא השתנה. בנתיב של תיקיית התוכנות יש אותיות שמשימה מתוזמנת של Windows לא יכולה להשתמש בהן.
settings-instead-path-filter = שום דבר לא השתנה. כלי אחר שינה את הדרך שבה Windows מפעיל את מנהל המשימות שלו.
settings-instead-policy = שום דבר לא השתנה. הארגון שלך לא מאפשר לפתוח מנהל משימות.
settings-instead-app-locker = שום דבר לא השתנה. במחשב הזה יש כללים שקובעים אילו תוכנות מותר להפעיל. הם עלולים לחסום את Tasklumen בכל רגע, ואז שום מנהל משימות לא ייפתח.
settings-instead-blocked = שום דבר לא השתנה. Tasklumen לא יכול לפעול במקום מנהל המשימות של Windows במחשב הזה. ייתכן שתוכנת אבטחה או כלל של הארגון שלך חוסמים אותו.
settings-own = מנהל המשימות של Windows
settings-own-text = פותח את מנהל המשימות של Windows, גם כש־Tasklumen נפתח במקומו.
settings-own-open = פתיחה
instead-ask = לפתוח את Tasklumen במקום מנהל המשימות של Windows?
instead-ask-other = עכשיו התוכנה { $tool } נפתחת במקומו. Tasklumen יבוא במקומה, וכיבוי ההגדרה הזאת יחזיר את התוכנה { $tool } אם היא עדיין קיימת.
instead-ask-shortcut = Ctrl+Alt+Esc פותח את Tasklumen בלי לשנות שום דבר ב־Windows, כל עוד Tasklumen נשאר במגש. אם זה מספיק, אפשר לעצור כאן.
instead-ask-change = כשההגדרה הזאת פועלת, Windows מפעיל את Tasklumen במקום מנהל המשימות שלו. לשם כך ה־setup מגדיר ערך אחד ברישום ומוסיף שתי משימות מתוזמנות, שמחזירות את מנהל המשימות של Windows אם Tasklumen נפגם. מנהל המשימות של Windows עצמו לא משתנה.
instead-ask-security = חלק מתוכנות האבטחה, כמו Kaspersky ו־Malwarebytes, מדווחות על הערך הזה או מסירות אותו, כי גם נוזקות משתמשות בו. אפשר לכבות את זה כאן בכל עת. בלי Tasklumen, אפשר להסיר את Tasklumen בהגדרות > אפליקציות, או להקליד את זה בטרמינל שרץ כמנהל: { $command }
instead-ask-go = הפעלה

# The group Updates: whether Tasklumen asks GitHub once a day for a new version (PRIVACY.md). "GitHub",
# "Scoop" and "scoop update tasklumen" stay as they are. { $version } is a number such as 0.2.0.
settings-updates = עדכונים
settings-updates-check = לבדוק פעם ביום אם יש גרסה חדשה
settings-updates-not-asked = Tasklumen לא שואל כלום עד שמפעילים את זה. אחר כך הוא שואל את GitHub, שרואה את כתובת ה־IP שלך, כמו בכל הורדה.
settings-updates-off = Tasklumen לא שואל כלום. ה־setup מדף הגרסאות מתקין גרסה חדשה יותר.
settings-updates-on = Tasklumen שואל את GitHub פעם ביום, ו־GitHub רואה את כתובת ה־IP שלך, כמו בכל הורדה.
settings-updates-no-keys = לגרסה הזאת עוד אין מפתחות לבדוק בהם גרסה חדשה, ולכן היא לא שואלת כלום. ה־setup מדף הגרסאות מתקין גרסה חדשה יותר.
settings-updates-asking = שואלים את GitHub מה הגרסה החדשה ביותר.
settings-updates-newest = זו הגרסה החדשה ביותר.
settings-updates-newer = גרסה { $version } יצאה. ה־setup שלה בדף הגרסאות מתקין אותה במקום הגרסה הזאת.
settings-updates-scoop = גרסה { $version } יצאה. Scoop מעדכן את העותק הזה: scoop update tasklumen
settings-updates-unverified = אי אפשר היה לאמת את המידע על העדכון, ולכן שום דבר ממנו לא נשמר.
settings-updates-unconfirmed = אי אפשר היה לוודא שזו הגרסה האחרונה.
settings-updates-unpublished = אין כרגע מידע על עדכונים ב־GitHub. Tasklumen ישאל שוב מאוחר יותר.
settings-updates-unreachable = אין חיבור ל־GitHub. Tasklumen ישאל שוב מאוחר יותר.
settings-updates-now = לבדוק עכשיו
settings-updates-here = גרסה { $version } יצאה, והעותק הזה יכול להתקין אותה.
# The row of a newer version that this copy installs. { $percent } is a whole number from 0 to 100.
settings-update = גרסה { $version }
settings-update-ready = "התקנה" מורידה אותה מ־GitHub, וה־setup מציב אותה במקומה אחרי האישור של Windows. Tasklumen ייסגר לרגע וייפתח שוב.
settings-update-ready-app = "התקנה" מורידה אותה מ־GitHub ומציבה אותה במקום העותק הזה. Tasklumen ייסגר לרגע וייפתח שוב עם הגרסה החדשה.
settings-update-downloading = מורידים: { $percent }% כבר כאן.
settings-update-setup = ה־setup מתקין אותה. Windows מבקש קודם הרשאות מנהל, וחלון ה־setup מראה את השאר.
settings-update-exchanging = הקבצים החדשים באים במקום הישנים, והגרסה החדשה מופעלת. החלון שלה יבוא במקום החלון הזה.
settings-update-download-failed = ההורדה לא הסתיימה, ושום דבר לא השתנה. "התקנה" תנסה שוב.
settings-update-damaged = ההורדה לא תאמה את הגרסה שפורסמה, גם בפעם השנייה, ולכן היא נמחקה ושום דבר לא השתנה.
settings-update-no-setup = ה־setup של העותק הזה חסר או לא נפתח. ה־setup מדף הגרסאות מתקן את Tasklumen ומתקין את הגרסה החדשה.
settings-update-not-installed = ה־setup לא התקין אותה, ושום דבר לא השתנה: החלון שלו אמר למה, או שאף אחד לא אישר ב־Windows.
settings-update-not-exchanged = הקבצים החדשים לא יכלו לבוא במקום הישנים, ושום דבר לא השתנה: ייתכן שהתיקייה לקריאה בלבד, שהדיסק מלא או שקובץ בשימוש. הגרסה החדשה נמצאת גם בדף הגרסאות.
settings-update-not-proven = הגרסה החדשה לא הראתה כאן נתונים בזמן, ולכן הקבצים שלה הוסרו והגרסה הזאת חזרה. שום דבר אחר לא השתנה.
settings-update-install = התקנה
settings-update-cancel = ביטול
settings-releases = גרסאות
settings-releases-text = כל גרסה של Tasklumen עם ה־setup שלה ומה השתנה בה, ב־GitHub.
settings-releases-open = פתיחה
settings-crashes = דוחות קריסה
settings-crashes-send = שליחת דוח אחרי קריסה
settings-crashes-no-server = לגרסה הזאת עדיין אין כתובת לדוחות קריסה. היא לא כותבת, לא שואלת ולא שולחת דבר.
settings-crashes-never-text = שום דבר לא נשלח. מה שקריסה השאירה במחשב הזה נמחק בהפעלה הבאה.
settings-crashes-ask-text = אחרי קריסה, ההפעלה הבאה מציגה את הדוח המלא ושולחת אותו רק בהסכמתך.
settings-crashes-always-text = אחרי קריסה, ההפעלה הבאה שולחת את הדוח בלי לשאול: הגרסה של Tasklumen, הגרסה של Windows והמקום בקוד.
settings-crashes-sending = הדוח נשלח כעת…
settings-crashes-sent = הדוח נשלח.
settings-crashes-not-sent = לא ניתן היה לשלוח את הדוח. הוא נשאר במחשב הזה עד ההפעלה הבאה.
settings-crashes-refused = השרת לא קיבל את הדוח, ולכן הדוח נמחק.
settings-crashes-never = אף פעם
settings-crashes-ask = לשאול בכל פעם
settings-crashes-always = תמיד
crash-ask = Tasklumen נסגר באופן לא צפוי. לשלוח דוח?
crash-ask-text = זה הדוח המלא. הוא נשלח אל Solvaris, היוצרת של Tasklumen, ואין בו שמות של אפליקציות, קבצים או אנשים.
crash-ask-send = שליחה
crash-ask-delete = לא לשלוח
widget-off = כבוי
widget-small = קטן
widget-medium = בינוני
widget-large = גדול
widget-hide = הסתרת הווידג'ט
ask-stay = להשאיר את Tasklumen במגש?
ask-stay-text = הסמל שלו מראה כמה המעבד עסוק, ונדלק כש־Tasklumen מוצא מה מאט את המחשב. לחיצה עליו או Ctrl+Alt+Esc פותחים את החלון הזה שוב. אפשר לשנות את זה בהגדרות.
ask-stay-text-taken = הסמל שלו מראה כמה המעבד עסוק, ונדלק כש־Tasklumen מוצא מה מאט את המחשב. לחיצה עליו פותחת את החלון הזה שוב. אפשר לשנות את זה בהגדרות.
ask-stay-button = להשאיר במגש
ask-stay-quit = יציאה

## The menu of the icon in the tray, and what it says when no window opens.

tray-open = פתיחת Tasklumen
tray-windows = פתיחת מנהל המשימות של Windows
tray-give-up-admin = ויתור על הרשאות המנהל
tray-quit = יציאה
tray-no-window = אי אפשר לפתוח את החלון. מנהל המשימות של Windows נפתח במקומו.

## App history (system-pages.md 2.1): what each app used over whole days. "Approximate" is part of the label, because the time is added up from samples.

history-today = היום
history-clear = ניקוי ההיסטוריה
history-name = שם
history-apps = { $count ->
    [one] תוכנה אחת
    [two] שתי תוכנות
   *[other] { $count } תוכנות
}
history-cpu = זמן מעבד, בקירוב
history-io = נקרא ונכתב
history-net = רשת
history-more = { $count ->
    [0] תוכנות אחרות וחלקים של Windows
    [one] עוד תוכנה אחת או חלק של Windows
    [two] עוד שתי תוכנות וחלקים של Windows
   *[other] עוד { $count } תוכנות וחלקים של Windows
}
history-no-net = אי אפשר לקרוא את השימוש ברשת. זה דורש את השירות של Tasklumen, שלא פעל בזמן שהתוכנה הזאת הייתה בשימוש.
history-net-part = השימוש ברשת נמדד רק בזמן שהשירות של Tasklumen פעל.
history-nothing = { $days ->
    [1] עוד לא נרשם שום דבר היום.
   *[other] עוד לא נרשם שום דבר ב־{ $days } הימים האחרונים.
}
history-off = אין היסטוריה כשהיא כבויה. אפשר להפעיל אותה בהגדרות.
history-since = נרשם במחשב הזה מאז { $day } ב{ $month ->
    [1] ינואר
    [2] פברואר
    [3] מרץ
    [4] אפריל
    [5] מאי
    [6] יוני
    [7] יולי
    [8] אוגוסט
    [9] ספטמבר
    [10] אוקטובר
    [11] נובמבר
   *[12] דצמבר
}. שום דבר מלפני כן לא ידוע.

## Look back (system-surfaces.md 2.2). <b>...</b> is the number that the title stresses.

look-title-hour = { $count ->
    [0] שום דבר לא האט את המחשב בשעה האחרונה.
    [one] משהו האט את המחשב <b>פעם אחת</b> בשעה האחרונה.
    [two] משהו האט את המחשב <b>פעמיים</b> בשעה האחרונה.
   *[other] משהו האט את המחשב <b>{ $count } פעמים</b> בשעה האחרונה.
}
look-title-day = { $count ->
    [0] שום דבר לא האט את המחשב ב־24 השעות האחרונות.
    [one] משהו האט את המחשב <b>פעם אחת</b> ב־24 השעות האחרונות.
    [two] משהו האט את המחשב <b>פעמיים</b> ב־24 השעות האחרונות.
   *[other] משהו האט את המחשב <b>{ $count } פעמים</b> ב־24 השעות האחרונות.
}
look-title-week = { $count ->
    [0] שום דבר לא האט את המחשב ב־7 הימים האחרונים.
    [one] משהו האט את המחשב <b>פעם אחת</b> ב־7 הימים האחרונים.
    [two] משהו האט את המחשב <b>פעמיים</b> ב־7 הימים האחרונים.
   *[other] משהו האט את המחשב <b>{ $count } פעמים</b> ב־7 הימים האחרונים.
}
look-title-month = { $count ->
    [0] שום דבר לא האט את המחשב ב־30 הימים האחרונים.
    [one] משהו האט את המחשב <b>פעם אחת</b> ב־30 הימים האחרונים.
    [two] משהו האט את המחשב <b>פעמיים</b> ב־30 הימים האחרונים.
   *[other] משהו האט את המחשב <b>{ $count } פעמים</b> ב־30 הימים האחרונים.
}
look-off = מבט לאחור דורש את ההיסטוריה.
look-open-settings = פתיחת ההגדרות
look-back = חזרה
look-yesterday = אתמול
look-at-yesterday = אתמול ב־{ $time }
look-date = { $day } ב{ $month ->
    [1] ינואר
    [2] פברואר
    [3] מרץ
    [4] אפריל
    [5] מאי
    [6] יוני
    [7] יולי
    [8] אוגוסט
    [9] ספטמבר
    [10] אוקטובר
    [11] נובמבר
   *[12] דצמבר
}
look-seconds = { $seconds } שנ׳
look-minutes = { $minutes } דק׳
look-hours = { $minutes ->
    [0] { $hours } שע׳
   *[other] { $hours } שע׳ { $minutes } דק׳
}
look-gap-times = { $from } עד { $to }
look-gap-off = המחשב היה כבוי
look-gap-asleep = המחשב היה במצב שינה
look-gap-paused = ההיסטוריה הייתה מושהית
look-gap-not-running = Tasklumen לא פעל
look-gap-unknown = שום דבר לא נמדד כאן
look-said = מה Tasklumen אמר ב־{ $time }
look-when = מ־{ $from } עד { $to }, { $length }.
look-show-app = הצגת התוכנה { $app } בתהליכים
look-app-gone = התוכנה { $app } לא פועלת עכשיו.
look-open = מבט לאחור
look-range-off = ההיסטוריה לא נשמרת לזמן ארוך כל כך.
look-list = מה האט את המחשב
look-row = { $time }, { $title }, { $length }
look-row-day = { $day }, { $time }, { $title }, { $length }
look-picture = { $range }. { $times }. { $count ->
    [0] שום דבר לא היה מעל הקו.
    [one] פעם אחת מעל הקו.
    [two] פעמיים מעל הקו.
   *[other] { $count } פעמים מעל הקו.
}
look-picture-gap = { $times }, { $words }.
look-picture-at = { $day } { $time }
look-picture-waiting = { $range }. { $times }.

## The command line: `tl history` and `tl ps`.

past-processor = השתמשו הכי הרבה במעבד, בממוצע
past-memory = השתמשו בהכי הרבה זיכרון, בממוצע
past-nothing = שום דבר לא נרשם בזמן הזה.
past-since = נרשם מאז: { $day } { $time }
past-until = נרשם עד: { $day } { $time }
ps-more = { $count ->
    [one] יש עוד אחד. אפשר להוסיף --all כדי לראות אותו.
    [two] יש עוד שניים. אפשר להוסיף --all כדי לראות אותם.
   *[other] יש עוד { $count }. אפשר להוסיף --all כדי לראות אותם.
}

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

a11y-head = { $head }. { $text }
a11y-percent = { $count ->
    [one] { $value } אחוז
   *[other] { $value } אחוזים
}
a11y-kilobytes = { $value } קילו־בייט
a11y-megabytes = { $value } מגה־בייט
a11y-gigabytes = { $value } ג'יגה־בייט
a11y-kilobits = { $value } קילו־ביט
a11y-megabits = { $value } מגה־ביט
a11y-gigabits = { $value } ג'יגה־ביט
a11y-per-second = { $value } לשנייה
a11y-hours = { $count ->
    [one] שעה אחת
    [two] שעתיים
   *[other] { $count } שעות
}
a11y-minutes = { $count ->
    [one] דקה אחת
    [two] שתי דקות
   *[other] { $count } דקות
}
a11y-seconds = { $count ->
    [one] שנייה אחת
    [two] שתי שניות
   *[other] { $count } שניות
}
a11y-column = { $app }, { $value }
a11y-column-lit = { $app }, { $value }, מוזכרת במשפט
a11y-row-lit = { $name }, מוזכרת במשפט
a11y-show-in = { $words }, להציג ב{ $page }
a11y-others = כל השאר יחד, { $value }
a11y-free = פנוי, { $value }
a11y-reading = { $resource }, { $value }
a11y-reading-of = { $resource }, { $pct }, { $value } מתוך { $total }
a11y-reading-over = { $resource }, { $value }, מעל הסימון של { $limit }
a11y-series = { $title }. עכשיו { $now }, הנמוך ביותר { $low }, הגבוה ביותר { $high }.
a11y-series-limit = { $title }. עכשיו { $now }, הנמוך ביותר { $low }, הגבוה ביותר { $high }. הסימון ב־{ $limit }.
a11y-series-none = { $title }. אין מדידה בזמן הזה.
a11y-no-reading = אין מדידה
a11y-hour = { $count ->
    [0] השעה האחרונה. אף דקה לא הייתה מעל הקו.
    [one] השעה האחרונה. דקה אחת הייתה מעל הקו.
    [two] השעה האחרונה. שתי דקות היו מעל הקו.
   *[other] השעה האחרונה. { $count } דקות היו מעל הקו.
}
a11y-tile = { $app }, { $value } מתוך { $total }
a11y-missing = { $reading }: אי אפשר לקרוא, { $why }
a11y-by-app = { $resource } לפי תוכנה
a11y-devices = התקנים
a11y-device-lit = { $reading }, מדווח בדף "{ $page }"
a11y-adapter = { $name }, התקבל { $down }, נשלח { $up }
a11y-range = הזמן שמוצג
a11y-core = ליבה { $core }, עכשיו { $now }, הגבוה ביותר { $high }
a11y-core-two = ליבה { $core }, הליך משנה ראשון עכשיו { $now }, הגבוה ביותר { $high }, הליך משנה שני עכשיו { $other }, הגבוה ביותר { $other-high }
a11y-thread = הליך משנה { $core }, עכשיו { $now }, הגבוה ביותר { $high }
a11y-sorted-a = ממוין לפי { $column }, לפי סדר האלף־בית
a11y-sorted = ממוין לפי { $column }, הגדול קודם
a11y-sorted-up = ממוין לפי { $column }, הקטן קודם

## The names of groups that are parts of Windows
title-shared-host = מארח שירותים ({ $count } שירותים)
title-nothing-to-see = (שם בלי תווים נראים)
title-virtual-machines = מכונות וירטואליות

## The command palette (system-pages.md 2.7). { $app } is the name of an app.
palette-field = תוכנה, דף, פקודה, קובץ או פורט
palette-esc = Esc
palette-find = איתור
palette-apps = תוכנות ותהליכים
palette-commands = פקודות
palette-pages = דפים
palette-history = היסטוריה
palette-numbers = מספרים
palette-services = שירותים
palette-last = בשימוש לאחרונה
palette-find-path = איזו תוכנה משתמשת בקובץ או בתיקייה האלה?
palette-find-port = איזו תוכנה משתמשת בפורט { $port }?
palette-ask-close = לבקש מהתוכנה { $app } להיסגר
palette-end = סיום התוכנה { $app }…
palette-file = פתיחת מיקום הקובץ של התוכנה { $app }
palette-ended = הסתיים
palette-pause-hour = השהיית ההיסטוריה לשעה
palette-pause-tomorrow = השהיית ההיסטוריה עד מחר
palette-save-copy = שמירת עותק של ההיסטוריה
palette-measure = למדוד עכשיו
palette-pause = עצירת המספרים
palette-go-on = להמשיך את המספרים
# { $text } is what was typed.
palette-nothing = שום דבר כאן לא נקרא "{ $text }".
palette-what = אפשר להקליד שם של תוכנה, דף, פקודה או שירות, נתיב של קובץ או מספר פורט.

## Find (system-pages.md 2.6): which app uses a file, a folder or a port. { $app } is the name of an app, { $server } the name of another computer. <b>...</b> is what the title stresses.
nav-find = איתור מי משתמש בקובץ, בתיקייה או בפורט
find-open = איתור קובץ או פורט
find-back = חזרה לתהליכים
find-title = איזו תוכנה משתמשת בזה?
find-field = קובץ, תיקייה או מספר פורט
find-choose-file = בחירת קובץ
find-choose-folder = בחירת תיקייה
find-wrong = זה לא נתיב ולא מספר פורט.
find-hint-file = קובץ או תיקייה
find-hint-file-what = למה אי אפשר למחוק קובץ, להעביר אותו או לשנות את שמו. אפשר גם לגרור אותו לכאן.
find-hint-port = מספר פורט
find-hint-port-what = איזו תוכנה עונה במחשב הזה, למשל 5173.
find-not-kept = Tasklumen לא שומר את מה שמחפשים.
find-looking = מחפשים תוכנות שמשתמשות בזה…
find-looking-file = מחפשים תוכנות שמשתמשות בקובץ הזה…
find-looking-folder = מחפשים תוכנות שמשתמשות בתיקייה הזאת…
find-looking-port = מחפשים את התוכנה שמשתמשת בפורט { $port }…
find-stop = הפסקת החיפוש
find-seconds = זה לוקח 3 שניות לכל היותר.
find-file = התוכנה { $app } מחזיקה את הקובץ הזה פתוח.
find-file-many = { $count ->
    [one] <b>תוכנה אחת</b> מחזיקה את הקובץ הזה פתוח.
    [two] <b>שתי תוכנות</b> מחזיקות את הקובץ הזה פתוח.
   *[other] <b>{ $count } תוכנות</b> מחזיקות את הקובץ הזה פתוח.
}
find-folder = התוכנה { $app } משתמשת במשהו בתיקייה הזאת.
find-folder-many = { $count ->
    [one] <b>תוכנה אחת</b> משתמשת במשהו בתיקייה הזאת.
    [two] <b>שתי תוכנות</b> משתמשות במשהו בתיקייה הזאת.
   *[other] <b>{ $count } תוכנות</b> משתמשות במשהו בתיקייה הזאת.
}
find-port = התוכנה { $app } משתמשת בפורט { $port }.
find-port-many = { $count ->
    [one] <b>תוכנה אחת</b> משתמשת בפורט { $port }.
    [two] <b>שתי תוכנות</b> משתמשות בפורט { $port }.
   *[other] <b>{ $count } תוכנות</b> משתמשות בפורט { $port }.
}
find-nobody-file = <b>אף תוכנה</b> לא מחזיקה את הקובץ הזה פתוח.
find-nobody-folder = <b>אף תוכנה</b> לא משתמשת בתיקייה הזאת.
# Some processes could not be checked, so nothing is said about all apps.
find-nobody-partial = <b>אף תוכנה</b> לא נמצאה.
find-nobody-port = <b>אף תוכנה</b> לא משתמשת בפורט { $port }.
find-nobody-port-why = הדף הזה ממשיך לחפש, כך שתוכנה שתתחיל להשתמש בו תופיע כאן.
find-port-left = תוכנה סגרה חיבור בפורט הזה. Windows משאיר את הפורט תפוס לכמה דקות אחרי זה.
find-permissions-file = אם Windows עדיין מסרב למחוק או להעביר אותו, ייתכן שהסיבה היא ההרשאות של הקובץ.
find-permissions-folder = אם Windows עדיין מסרב למחוק או להעביר אותה, ייתכן שהסיבה היא ההרשאות של התיקייה.
find-partial = ייתכן שהרשימה לא מלאה.
find-partial-file = חלק מהתהליכים שייכים ל־Windows או למשתמש אחר, ואי אפשר היה לבדוק אותם.
find-partial-folder = חלק מהתהליכים שייכים ל־Windows או למשתמש אחר, ואי אפשר היה לבדוק אותם, ותיקייה גדולה עשויה לדרוש יותר מ־3 שניות.
find-partial-stopped = החיפוש נעצר לפני שהסתיים.
find-only-this-pc = אפשר לראות רק את התוכנות במחשב הזה, לא את אלה שבמחשב האחר.
find-likely-means = "סביר" אומר ש־Windows משייך את הקובץ לתוכנה הזאת, אבל התוכנה לא אישרה שהיא צריכה אותו.
find-again = לבדוק שוב
find-location = פתיחת מיקום הקובץ
find-location-failed = אי אפשר להציג את המקום הזה.
find-nothing-there = אין שום דבר בנתיב הזה.
find-nothing-there-why = ייתכן שהוא הועבר, שהשם שלו שונה או שהוא נמחק.
find-denied = Windows לא מאפשר ל־Tasklumen להסתכל על זה.
find-denied-why = ייתכן שזה שייך ל־Windows או למשתמש אחר.
find-failed = Tasklumen לא הצליח להסתכל על זה.
find-failed-why = Windows דיווח על שגיאה { $code }.
find-ports-failed = אי אפשר לקרוא את הפורטים.
find-server = הנתיב הזה מוביל למחשב אחר, <b>{ $server }</b>.
find-server-why = כדי להסתכל שם, Windows מתחבר ל־{ $server } בשם שלך. שרת שלא סומכים עליו עלול לנצל את זה.
find-server-not-yet = Tasklumen עוד לא פנה אליו. הוא גם רואה רק את התוכנות במחשב הזה, לא את אלה שב־{ $server }.
find-server-no = לא להסתכל
find-server-yes = להסתכל ב־{ $server }
find-app = תוכנה
find-uses = שימוש
find-sure = כמה בטוח
find-protocol = פרוטוקול
find-here = במחשב הזה
find-there = הצד השני
find-certain = בטוח
find-likely = סביר
find-folder-itself = התיקייה עצמה
# { $file } is the first one, { $count } how many more there are.
find-uses-more = { $file } ועוד { $count }
find-more = ועוד { $count }
find-rows-more = { $count ->
    [one] עוד חיבור אחד לא מוצג.
    [two] עוד שני חיבורים לא מוצגים.
   *[other] עוד { $count } חיבורים לא מוצגים.
}
find-so-far = { $count } עד עכשיו
find-entries = { $count ->
    [one] רשומה אחת
    [two] שתי רשומות
   *[other] { $count } רשומות
}
find-state-waiting = ממתין לחיבורים
find-state-connected = מחובר
find-state-connecting = מתחבר
find-state-closing = נסגר
# UDP, which has no connections.
find-state-open = פתוח
find-no-app = אי אפשר לקרוא את התוכנה. היא הסתיימה לפני ש־Tasklumen הספיק לשאול, או שהיא רק התחילה.
find-no-other-side = עוד אין צד שני. התוכנה ממתינה לחיבור.
find-no-other-side-udp = UDP עובד בלי צד שני קבוע.

## The question of the app while setup removes Tasklumen.

uninstall-ask = למחוק גם את ההגדרות ואת ההיסטוריה?
uninstall-text =
    הן נמצאות בתיקייה הזאת:
    { $folder }
    אי אפשר לשחזר היסטוריה שנמחקה. מה שנשאר יחזור כשמתקינים את Tasklumen בפעם הבאה.
# A copy for one user removes itself: Windows' own buttons Yes, No and Cancel answer it.
uninstall-own-ask = להסיר את Tasklumen מהמחשב הזה?
uninstall-own-data =
    ההגדרות וההיסטוריה שלך נמצאות בתיקייה הזאת:
    { $folder }
    "כן" מוחק גם אותן, ואי אפשר לשחזר היסטוריה שנמחקה. "לא" משאיר אותן להתקנה הבאה של Tasklumen. "ביטול" לא משנה שום דבר.
uninstall-own-running = Tasklumen לא הסתיים, ולכן שום דבר לא הוסר. לפתוח את מנהל המשימות של Windows כדי לסיים אותו?
uninstall-own-in-use = תוכנות משתמשות בקבצים האלה של Tasklumen: { $files }. שום דבר אחר לא הוסר. אחרי שסוגרים את התוכנות האלה, אפשר להסיר את Tasklumen שוב.
uninstall-own-program =
    Tasklumen הוסר, אבל אי אפשר היה למחוק את התיקייה שלו:
    { $folder }
    אפשר למחוק אותה ידנית.

## The page Now at the first start.

first-title = דבר אחד שכדאי לדעת
first-history = { $days ->
    [one] ההיסטוריה נשמרת במחשב הזה יום אחד
    [two] ההיסטוריה נשמרת במחשב הזה יומיים
   *[other] ההיסטוריה נשמרת במחשב הזה { $days } ימים
}
first-history-text = שמות של תוכנות ומה הן צרכו. שום דבר לא נשלח.
first-off = כיבוי
first-settings = כל ההגדרות
