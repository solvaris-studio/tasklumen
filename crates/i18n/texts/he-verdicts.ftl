### Tasklumen in Hebrew: the sentences, buttons and reasons. The same names, marks and values as en-verdicts.ftl.
### The code adds U+200F before each finished message and U+200E around each value (rules.md 6.1). Do not write them here. One exception: U+200F before the comma in now-hour-event, because a name in Latin letters and a number stand on its two sides.
### An app name always follows a noun ("התוכנה { $app }"), so the verb agrees with the noun. <br/> stands before the noun.
### Form of address: neither male nor female. A button is an infinitive or a noun: "לבקש", "הצגת", "פתיחת".
### A message that is missing here is shown in English. A test lists them.

verdict-checking = בודקים מה המחשב עושה…
verdict-calm = המחשב עובד כרגיל.<br/>שום דבר שאפשר למדוד לא מאט אותו.
verdict-calm-with-note = המחשב עובד כרגיל.<br/>כדאי לדעת:
verdict-unsure-normal = אי אפשר לדעת מה מרגיש איטי. המעבד, הזיכרון והדיסק נראים כרגיל.
verdict-unsure-busy = המחשב עמוס, אבל אין סיבה אחת שבולטת.
verdict-unsure-missing = { $count ->
    [one] אי אפשר לדעת בוודאות: מדידה אחת לא זמינה כרגע.
    [two] אי אפשר לדעת בוודאות: שתי מדידות לא זמינות כרגע.
   *[other] אי אפשר לדעת בוודאות: { $count } מדידות לא זמינות כרגע.
}
verdict-unsure-back = עוד אי אפשר לדעת בוודאות: חלק מהמדידות היו חסרות עד לפני רגע.

mem-low-named = <res>הזיכרון</res> כמעט מלא: { $free } מתוך { $total } פנויים.<br/>התוכנה <lit>{ $app }</lit> משתמשת הכי הרבה: { $size }.
mem-low-growing = <res>הזיכרון</res> כמעט מלא.<br/>התוכנה <lit>{ $app }</lit> גדלה מ־{ $from } ל־{ $to }.
mem-low = <lit>הזיכרון</lit> כמעט מלא: { $free } מתוך { $total } פנויים.
mem-commit = <lit>הזיכרון</lit> של המחשב כמעט נגמר, כולל המקום בדיסק שמשמש כזיכרון נוסף.
mem-commit-event = <lit>הזיכרון</lit> של המחשב כמעט נגמר בדקות האחרונות.
mem-growing-minutes = { $minutes ->
    [one] התוכנה <lit>{ $app }</lit> משתמשת בעוד ועוד <res>זיכרון</res>: מ־{ $from } ל־{ $to } בדקה אחת.
    [two] התוכנה <lit>{ $app }</lit> משתמשת בעוד ועוד <res>זיכרון</res>: מ־{ $from } ל־{ $to } בשתי דקות.
   *[other] התוכנה <lit>{ $app }</lit> משתמשת בעוד ועוד <res>זיכרון</res>: מ־{ $from } ל־{ $to } ב־{ $minutes } דקות.
}
mem-growing-hours = { $hours ->
    [one] התוכנה <lit>{ $app }</lit> משתמשת בעוד ועוד <res>זיכרון</res>: מ־{ $from } ל־{ $to } בשעה אחת.
    [two] התוכנה <lit>{ $app }</lit> משתמשת בעוד ועוד <res>זיכרון</res>: מ־{ $from } ל־{ $to } בשעתיים.
   *[other] התוכנה <lit>{ $app }</lit> משתמשת בעוד ועוד <res>זיכרון</res>: מ־{ $from } ל־{ $to } ב־{ $hours } שעות.
}

cpu-named = <res>המעבד</res> עסוק ב־{ $pct }.<br/>התוכנה <lit>{ $app }</lit> משתמשת ב־{ $share }.
cpu-foreground = התוכנה <lit>{ $app }</lit> עובדת קשה: היא משתמשת ב־{ $share } <res>מהמעבד</res>.
cpu-many = { $count ->
    [one] <lit>המעבד</lit> עסוק ב־{ $pct }. תוכנה אחת עושה את רוב העבודה.
    [two] <lit>המעבד</lit> עסוק ב־{ $pct }. שתי תוכנות מתחלקות ברוב העבודה.
   *[other] <lit>המעבד</lit> עסוק ב־{ $pct }. { $count } תוכנות מתחלקות ברוב העבודה.
}
cpu-busy = <lit>המעבד</lit> עסוק ב־{ $pct }.
cpu-driver = <lit>המעבד</lit> עסוק בטיפול באותות מהחומרה. ייתכן שצריך לבדוק התקן או את מנהל ההתקן שלו.

disk-busy-named = <res>הדיסק</res> עסוק לגמרי.<br/>התוכנה <lit>{ $app }</lit> קוראת וכותבת הכי הרבה: { $speed }.
disk-busy-likely = <lit>הדיסק</lit> עסוק לגמרי.<br/>נראה שהתוכנה { $app } קוראת וכותבת הכי הרבה.
disk-busy = <lit>הדיסק</lit> עסוק לגמרי, ולכן פתיחת תוכנות וקבצים נמשכת יותר זמן.
disk-slow = <lit>אחד הדיסקים</lit> עונה לאט מאוד: כל בקשה נמשכת { $latency }.
disk-silent = <lit>דיסק</lit> אחד לא עונה. תוכנות שצריכות אותו נאלצות להמתין.

throttle-heat = <lit>המחשב</lit> חם והאט את עצמו ל־{ $pct } מהמהירות הרגילה.
throttle-power = המחשב מגביל את <lit>המעבד</lit> ל־{ $pct } מהמהירות הרגילה.
throttle-saver = <lit>המחשב</lit> חוסך בחשמל, ולכן הוא עובד לאט יותר.

update-installing = <lit>Windows</lit> מתקין עדכונים<br/>ומשתמש ב־{ $pct } <res>מהמעבד</res>.
update-installing-disk = <lit>Windows</lit> מתקין עדכונים<br/>ומבצע { $pct } <res>מהקריאה והכתיבה</res>.
update-maintenance = <lit>Windows</lit> עסוק בתחזוקה של עדכונים<br/>ומשתמש ב־{ $pct } <res>מהמעבד</res>.
update-maintenance-disk = <lit>Windows</lit> עסוק בתחזוקה של עדכונים<br/>ומבצע { $pct } <res>מהקריאה והכתיבה</res>.
update-running = <lit>Windows</lit> מתקין עדכונים.

av-scan = <lit>אבטחת Windows</lit> סורקת את הקבצים<br/>ומשתמשת ב־{ $pct } <res>מהמעבד</res>.
av-scan-disk = <lit>אבטחת Windows</lit> סורקת את הקבצים<br/>ומבצעת { $pct } <res>מהקריאה והכתיבה</res>.
av-scan-plain = <lit>אבטחת Windows</lit> סורקת את הקבצים.
av-busy = <lit>אבטחת Windows</lit> משתמשת ב־{ $pct } <res>מהמעבד</res>.

gpu-busy = <res>הכרטיס הגרפי</res> עסוק ב־{ $pct }.<br/>התוכנה <lit>{ $app }</lit> משתמשת בו הכי הרבה.
gpu-busy-generic = <lit>הכרטיס הגרפי</lit> עסוק ב־{ $pct }.
gpu-memory = <lit>זיכרון הגרפיקה</lit> כמעט מלא: { $size } מתוך { $total }.

startup-busy = { $count ->
    [one] <lit>המחשב</lit> עדיין עולה. תוכנה אחת נפתחת.
    [two] <lit>המחשב</lit> עדיין עולה. שתי תוכנות נפתחות.
   *[other] <lit>המחשב</lit> עדיין עולה. { $count } תוכנות נפתחות.
}

space-critical = <lit>כונן { $drive }</lit> מלא: רק { $free } פנויים. ייתכן ש־Windows לא יעבוד כמו שצריך.

net-full = <lit>החיבור לרשת</lit> מנוצל במלואו, ולכן אתרים והורדות עשויים להיות איטיים.
net-full-named = <res>החיבור לרשת</res> מנוצל במלואו.<br/>התוכנה <lit>{ $app }</lit> משתמשת הכי הרבה: { $speed }.
net-loss = <lit>הרשת</lit> לא יציבה: { $pct } מהנתונים נשלחו שוב.
net-offline = <lit>המחשב</lit> לא מחובר לאינטרנט.

hung-named = התוכנה <lit>{ $app }</lit> לא מגיבה.
hung-many = { $count ->
    [one] <lit>תוכנה אחת</lit> לא מגיבה.
    [two] <lit>שתי תוכנות</lit> לא מגיבות.
   *[other] <lit>{ $count } תוכנות</lit> לא מגיבות.
}

## Only ever an "also" line. No subject, so no <lit>. The name of an app ({ $app }) can be clicked as everywhere.

cpu-one-core = התוכנה { $app } מנצלת עד הסוף חלק אחד של <res>המעבד</res>. ייתכן שהיא לא יכולה לעבוד מהר יותר.
disk-busy-other = <res>כונן { $drive }</res> עסוק לגמרי.
gpu-own = התוכנה { $app } משתמשת בכל <res>הכרטיס הגרפי</res>. זה רגיל במשחקים ובעבודה עם וידאו.
space-low = <res>כונן { $drive }</res> כמעט מלא: { $free } מתוך { $total } פנויים.
update-restart = Windows צריך הפעלה מחדש כדי לסיים להתקין עדכונים.

### What stands below the sentence, word for word from proof.md. label-early and the labels of buttons are those of rules.md 6.2.

## The reason (proof.md 3). Never with the name of the app, because the sentence has it.

why-easing = המצב משתפר. ההודעה תיעלם כשהשיפור יהיה ברור ויציב.
why-mem-paging = { $count ->
    [one] Windows צריך לקרוא מהדיסק במקום מהזיכרון פעם אחת בשנייה. במחשב הזה הזיכרון נחשב כמעט מלא כשפנויים { $limit } או פחות.
    [two] Windows צריך לקרוא מהדיסק במקום מהזיכרון פעמיים בשנייה. במחשב הזה הזיכרון נחשב כמעט מלא כשפנויים { $limit } או פחות.
   *[other] Windows צריך לקרוא מהדיסק במקום מהזיכרון { $count } פעמים בשנייה. במחשב הזה הזיכרון נחשב כמעט מלא כשפנויים { $limit } או פחות.
}
why-mem-limit = במחשב הזה הזיכרון נחשב כמעט מלא כשפנויים { $limit } או פחות. אז תוכנות עלולות להגיב לאט.
why-mem-low-growing = פנויים { $free } מתוך { $total }. במחשב הזה הזיכרון נחשב כמעט מלא כשפנויים { $limit } או פחות.
why-mem-commit = { $size } מתוך { $total } תפוסים, כולל המקום בדיסק שמשמש כזיכרון נוסף. כשלא נשאר כלום, תוכנות עלולות לא להיפתח או להיסגר בלי אזהרה.
why-mem-commit-event = Windows דיווח על זה. ייתכן שתוכנה נסגרה מעצמה.
why-mem-growing-service = השימוש בזיכרון גדל בהתמדה, וכמעט שום דבר לא התפנה. הפעלה מחדש של המחשב מחזירה את הזיכרון הזה.
why-mem-growing = השימוש של התוכנה בזיכרון גדל בהתמדה, וכמעט שום דבר לא התפנה. בעבודות מסוימות זה רגיל.
why-cpu-foreground = זו התוכנה שעובדים בה עכשיו, ולכן זה יכול להיות רגיל. ייתכן שתוכנות אחרות יצטרכו להמתין.
why-cpu-most = זה יותר מכל שאר התוכנות יחד. ייתכן שתוכנות אחרות יצטרכו להמתין.
why-cpu-busy = כשהמעבד עסוק כל כך, הכול עלול להגיב לאט.
why-app-unknown = כרגע אי אפשר לראות איזו תוכנה משתמשת הכי הרבה.
why-cpu-driver-one = חלק אחד של המעבד מקדיש { $pct } מהזמן שלו לאותות מהתקנים. בדרך כלל אלה רק אחוזים בודדים.
why-cpu-driver = אותות מהתקנים תופסים { $pct } מהזמן של המעבד. בדרך כלל אלה רק אחוזים בודדים.
why-disk-silent = { $count ->
    [one] הדיסק עסוק כבר שנייה אחת בלי לסיים אף בקשה. אם זה חוזר, כדאי להעתיק את הקבצים החשובים לדיסק אחר.
    [two] הדיסק עסוק כבר שתי שניות בלי לסיים אף בקשה. אם זה חוזר, כדאי להעתיק את הקבצים החשובים לדיסק אחר.
   *[other] הדיסק עסוק כבר { $count } שניות בלי לסיים אף בקשה. אם זה חוזר, כדאי להעתיק את הקבצים החשובים לדיסק אחר.
}
why-disk-wait = כל בקשה לדיסק נמשכת { $latency }. בדיסק הזה, פחות מ־{ $limit } זה רגיל.
why-disk-likely = כל בקשה לדיסק נמשכת { $latency }, ופחות מ־{ $limit } זה רגיל. Tasklumen יכול רק להעריך איזו תוכנה זו.
why-disk-slow = בדיסק { $drive }, פחות מ־{ $limit } זה רגיל. אם זה חוזר, כדאי להעתיק את הקבצים החשובים לדיסק אחר.
why-disk-slow-plain = בדיסק הזה, פחות מ־{ $limit } זה רגיל. אם זה חוזר, כדאי להעתיק את הקבצים החשובים לדיסק אחר.
why-throttle-heat = המעבד עובד לאט יותר עד שהוא מתקרר. בינתיים כל התוכנות איטיות יותר.
why-throttle-power-battery = המחשב פועל על סוללה, והרבה מחשבים ניידים איטיים יותר אז. חיבור המטען יכול לעזור.
why-throttle-power = סיבות אפשריות הן חום, מטען חלש, הגדרות החשמל או מגבלה שקבע יצרן המחשב.
why-throttle-power-desktop = סיבות אפשריות הן חום, הגדרות החשמל או מגבלה שקבע יצרן המחשב.
why-throttle-saver = Windows מוגדר לחסוך בחשמל. הסוללה ב־{ $pct }.
why-throttle-saver-on = Windows מוגדר לחסוך בחשמל. אפשר לשנות את זה בכל רגע.
why-update-long = זה נמשך יותר מהרגיל. הפעלה מחדש של המחשב יכולה לעזור.
why-update = עדכונים צריכים את המחשב לזמן מה ואז מסתיימים מעצמם. אפשר להמשיך לעבוד.
why-av-scan = סריקה צריכה את המחשב לזמן מה ואז מסתיימת מעצמה. אפשר להמשיך לעבוד.
why-av-busy = אבטחת Windows בודקת כל קובץ שתוכנות פותחות או משנות, ולכן העתקה או חילוץ של הרבה קבצים מעסיקים אותה.
why-gpu-shared = אין תוכנה אחת שמשתמשת ברובו.
why-gpu-busy-one = בינתיים סרטונים וחלונות שמוצגים בכרטיס הזה עלולים לקרטע. במחשב יש גם כרטיס נוסף.
why-gpu-busy = בינתיים סרטונים ותוכנות אחרות עלולים לקרטע.
why-gpu-memory = כשלא נשאר כלום, משחקים וסרטונים עלולים לקרטע.
why-startup = בדרך כלל זה משתפר אחרי כמה דקות.
why-space = Windows צריך כאן מקום פנוי בשביל עדכונים ובשביל הקבצים שלו.
why-space-memory = Windows משתמש כאן במקום הפנוי כזיכרון נוסף.
why-net-full-service = כרגע עוברים בחיבור { $speed } מתוך { $limit }. אפשר להציג איזו תוכנה משתמשת בו רק בעזרת השירות של Tasklumen.
why-net-full = כרגע עוברים בחיבור { $speed } מתוך { $limit }.
why-net-loss = סיבות נפוצות הן קליטת Wi-Fi חלשה, כבל רופף או נתב עמוס.
why-net-offline = כדאי לבדוק את הכבל או את חיבור ה־Wi-Fi. תוכנות שלא צריכות אינטרנט ממשיכות לעבוד.
why-hung-seconds = { $count ->
    [one] החלון שלה לא מגיב כבר שנייה אחת. ייתכן שהיא עוד תסיים את מה שהיא עושה.
    [two] החלון שלה לא מגיב כבר שתי שניות. ייתכן שהיא עוד תסיים את מה שהיא עושה.
   *[other] החלון שלה לא מגיב כבר { $count } שניות. ייתכן שהיא עוד תסיים את מה שהיא עושה.
}
why-hung-minutes = { $minutes ->
    [one] החלון שלה לא מגיב כבר דקה אחת. ייתכן שהיא עוד תסיים את מה שהיא עושה.
    [two] החלון שלה לא מגיב כבר שתי דקות. ייתכן שהיא עוד תסיים את מה שהיא עושה.
   *[other] החלון שלה לא מגיב כבר { $minutes } דקות. ייתכן שהיא עוד תסיים את מה שהיא עושה.
}
why-hung-hours = { $hours ->
    [one] החלון לא מגיב כבר שעה אחת.
    [two] החלון לא מגיב כבר שעתיים.
   *[other] החלון לא מגיב כבר { $hours } שעות.
}
why-hung-many = ייתכן שהן עוד יסיימו את מה שהן עושות.
why-unsure-over = ברגע זה המעבד, הזיכרון והדיסק שוב נראים כרגיל.
why-unsure-cpu-one = ב־20 השניות האחרונות המעבד היה עסוק ב־{ $pct }, יותר מחצי מזה בתוכנה אחת. תוכנות אחרות עלולות להגיב קצת יותר לאט.
why-unsure-cpu = ב־20 השניות האחרונות המעבד היה עסוק ב־{ $pct } בממוצע. תוכנות עלולות להגיב קצת יותר לאט.
why-unsure-disk = ב־20 השניות האחרונות הדיסק היה עסוק { $pct } מהזמן, וכל בקשה נמשכה { $latency }. פתיחה ושמירה של קבצים עלולות להימשך יותר זמן.
why-unsure-mem = ב־20 השניות האחרונות היו פנויים { $free } מתוך { $total } של זיכרון. מעבר בין תוכנות עלול להימשך יותר זמן.
why-unsure-missing = חסרים: { $names }.
why-unsure-back = כל המדידות חזרו. זה יימשך עוד כמה שניות.
why-unsure-speed = אבל המחשב מגביל את המעבד ל־{ $pct } מהמהירות הרגילה. ייתכן שזה מה שמורגש.
why-unsure-low = אבל המעבד עסוק ב־{ $pct }, בחלקו בעבודה שמפנה מקום לתוכנות אחרות. ייתכן שזה מה שמורגש.
why-unsure-also = ייתכן שהשורה למטה קשורה לזה. אם לא, כדאי להקליט דקה אחת בזמן שהמחשב מרגיש איטי.
why-unsure-normal = אם אפשר, כדאי להקליט דקה אחת בזמן שהמחשב מרגיש איטי. מי שעוזר יוכל לראות בקובץ מה קרה.

## Japanese and Chinese use another comma in list-join.

list-join = { $first }, { $second }
reading-processor = מעבד
reading-memory = זיכרון
reading-disk = דיסק
reading-network = רשת
reading-graphics = כרטיס גרפי
reading-hung = תוכנות שלא מגיבות
reading-services = שירותים
reading-events = אירועים של Windows
reading-power = מגבלות חשמל ומהירות

## How certain Tasklumen is of its answer. Nothing about security.

sure-high-seconds = { $count ->
    [one] ודאות גבוהה, נמדד במשך שנייה אחת.
    [two] ודאות גבוהה, נמדד במשך שתי שניות.
   *[other] ודאות גבוהה, נמדד במשך { $count } שניות.
}
sure-medium-seconds = { $count ->
    [one] ודאות בינונית, נמדד במשך שנייה אחת.
    [two] ודאות בינונית, נמדד במשך שתי שניות.
   *[other] ודאות בינונית, נמדד במשך { $count } שניות.
}
sure-high-minutes = { $count ->
    [one] ודאות גבוהה, נמדד במשך דקה אחת.
    [two] ודאות גבוהה, נמדד במשך שתי דקות.
   *[other] ודאות גבוהה, נמדד במשך { $count } דקות.
}
sure-medium-minutes = { $count ->
    [one] ודאות בינונית, נמדד במשך דקה אחת.
    [two] ודאות בינונית, נמדד במשך שתי דקות.
   *[other] ודאות בינונית, נמדד במשך { $count } דקות.
}
sure-high-hours = { $count ->
    [one] ודאות גבוהה, נמדד במשך שעה אחת.
    [two] ודאות גבוהה, נמדד במשך שעתיים.
   *[other] ודאות גבוהה, נמדד במשך { $count } שעות.
}
sure-medium-hours = { $count ->
    [one] ודאות בינונית, נמדד במשך שעה אחת.
    [two] ודאות בינונית, נמדד במשך שעתיים.
   *[other] ודאות בינונית, נמדד במשך { $count } שעות.
}
sure-high-reported = ודאות גבוהה, לפי דיווח של Windows.
sure-medium-reported = ודאות בינונית, לפי דיווח של Windows.
sure-early = { $count ->
    [one] תוצאה ראשונית, המדידה נמשכת: שנייה אחת מתוך { $needed }.
    [two] תוצאה ראשונית, המדידה נמשכת: 2 מתוך { $needed } שניות.
   *[other] תוצאה ראשונית, המדידה נמשכת: { $count } מתוך { $needed } שניות.
}
sure-early-once = { $count ->
    [one] תוצאה ראשונית, נמדד במשך שנייה אחת בלבד.
    [two] תוצאה ראשונית, נמדד במשך שתי שניות בלבד.
   *[other] תוצאה ראשונית, נמדד במשך { $count } שניות בלבד.
}
label-early = תוצאה ראשונית, המדידה נמשכת
label-ended = זה היה לפני רגע, מודדים שוב
measured-seconds = { $count ->
    [one] נמדד במשך שנייה אחת.
    [two] נמדד במשך שתי שניות.
   *[other] נמדד במשך { $count } שניות.
}
measured-minutes = { $count ->
    [one] נמדד במשך דקה אחת.
    [two] נמדד במשך שתי דקות.
   *[other] נמדד במשך { $count } דקות.
}
measured-hours = { $count ->
    [one] נמדד במשך שעה אחת.
    [two] נמדד במשך שעתיים.
   *[other] נמדד במשך { $count } שעות.
}
checking-progress = { $count } מתוך { $needed } שניות

## The note under the button (proof.md 5), and labels of buttons and links.

note-close-memory = יתפנו בערך { $size }. כדאי לשמור בה את העבודה קודם, לא כל תוכנה שואלת.
note-close-processor = יתפנו בערך { $share } מהמעבד. כדאי לשמור בה את העבודה קודם, לא כל תוכנה שואלת.
note-close = כדאי לשמור בה את העבודה קודם, לא כל תוכנה שואלת.
note-reopen = כדאי לשמור בה את העבודה קודם, לא כל תוכנה שואלת. אחרי פתיחה מחדש התוכנה צריכה בדרך כלל פחות זיכרון.
note-hung-explorer = עדיף לחכות קצת. סיום שלה סוגר גם את שורת המשימות ואת שולחן העבודה.
note-hung = שם אפשר לסיים את התוכנה. עבודה שלא נשמרה תאבד.
note-hung-many = שם אפשר לסיים אותן. עבודה שלא נשמרה תאבד.
note-processes = כל התוכנות, העסוקות ביותר קודם.
note-processes-plain = כל התוכנות, ומה כל אחת צורכת.
note-startup = שם אפשר לבחור אילו תוכנות ייפתחו עם הכניסה ל־Windows.
note-settings-update = שם אפשר להשהות עדכונים.
note-settings-maintenance = שם אפשר לראות אילו עדכונים הותקנו.
note-settings-scan = שם אפשר לראות את הסריקות של אבטחת Windows.
note-settings-security = שם אפשר לראות מה אבטחת Windows עושה.
note-settings-saver = שם אפשר לכבות את החיסכון בחשמל.
note-settings-storage = שם Windows מראה מה תופס מקום.
note-settings-network = שם אפשר לבדוק את החיבור.
note-cooling = כמה דברים פשוטים שיכולים לעזור.
note-record = שום דבר לא נשלח. ההקלטה נשמרת רק אם בוחרים לשמור אותה.
action-ask-close = לבקש מ־{ $app } להיסגר
action-show-app = הצגת התוכנה הזאת
action-about-service = על השירות
action-show-memory = מה משתמש בזיכרון
action-show-processes = הצגת התוכנות לפי שימוש
action-show-details = הצגת פרטי התהליך
action-show-performance = הצגת ביצועים
action-show-startup = הצגת תוכנות בהפעלה
action-open-settings = פתיחת ההגדרות של Windows
action-open-security = פתיחת אבטחת Windows
action-cooling-help = הצגת עצות לקירור
action-record = הקלטה של דקה אחת במחשב הזה
action-feels-slow = עדיין מרגיש איטי
nav-look-back = מבט לאחור

## The picture (proof.md 6).

title-windows-update = עדכוני Windows
title-windows-security = אבטחת Windows
chart-disk = הדיסק בדקה האחרונה
now-in-all = בסך הכול
now-no-app = לא בשימוש של אף תוכנה
now-ago-minutes = { $minutes ->
    [one] לפני דקה
    [two] לפני שתי דקות
   *[other] לפני { $minutes } דקות
}
now-ago-hours = { $hours ->
    [one] לפני שעה
    [two] לפני שעתיים
   *[other] לפני { $hours } שעות
}

## The last hour on the calm page (proof.md 7).

now-hour-line = מעל הקו הזה המחשב עלול להרגיש איטי
now-hour-gap-before = שום דבר לא הוקלט
now-hour-gap = Tasklumen לא פעל
now-hour-gap-inside = כאן לא נמדד דבר
span-seconds = { $count ->
    [one] שנייה אחת
    [two] שתי שניות
   *[other] { $count } שניות
}
span-minutes = { $count ->
    [one] דקה אחת
    [two] שתי דקות
   *[other] { $count } דקות
}
span-hours = { $count ->
    [one] שעה אחת
    [two] שעתיים
   *[other] { $count } שעות
}

## Short titles (proof.md 8). They have no tense: they are right for now and for last week.

short-with-app = { $what }: { $app }
short-with-app-likely = { $what }, כנראה { $app }
short-memory = זיכרון כמעט מלא
short-commit = הזיכרון כמעט נגמר
short-growing = שימוש גדל בזיכרון
short-processor = מעבד עסוק
short-driver = מעבד עסוק בהתקנים
short-one-core = חלק אחד של המעבד מנוצל עד הסוף
short-disk = דיסק עסוק
short-drive-busy = כונן { $drive } עסוק
short-disk-slow = דיסק איטי
short-heat = האטה בגלל חום
short-power = האטה בגלל מגבלת חשמל
short-saver = חיסכון בחשמל פועל
short-update = עדכוני Windows
short-restart = נדרשת הפעלה מחדש לעדכונים
short-scan = סריקת אבטחה
short-security = אבטחת Windows עסוקה
short-graphics = כרטיס גרפי עסוק
short-graphics-memory = זיכרון הגרפיקה כמעט מלא
short-startup = המחשב עולה
short-space-low = כונן { $drive } כמעט מלא
short-space = כונן { $drive } מלא
short-network = הרשת מנוצלת במלואה
short-loss = רשת לא יציבה
short-offline = אין אינטרנט
short-hung = תוכנה לא מגיבה
short-hung-many = תוכנות לא מגיבות
short-calm = פועל כרגיל
short-unsure = עמוס, הסיבה לא ברורה
short-no-reading = חסרות מדידות
short-marked-slow = סומן כאיטי
short-checking = בודקים

## already open. $name and $drive come from the page.

head-processor-slowed = <res>המעבד</res> עסוק ב־{ $pct } ומוגבל ל־{ $limit } מהמהירות הרגילה.
head-processor-low = <res>המעבד</res> עסוק ב־{ $pct }, בחלקו בעבודה שמפנה מקום לתוכנות אחרות.
head-processor-normal = <res>המעבד</res> עסוק ב־{ $pct }. זה רגיל.
head-processor = <res>המעבד</res> עסוק ב־{ $pct }.
head-memory-low = <res>הזיכרון</res> כמעט מלא: { $free } מתוך { $total } פנויים.
head-memory-commit = <res>הזיכרון</res> כמעט נגמר: { $size } מתוך { $total } תפוסים, כולל המקום בדיסק שמשמש כזיכרון נוסף.
head-memory-normal = פנויים { $free } מתוך { $total } של <res>זיכרון</res>. זה מספיק.
head-memory = פנויים { $free } מתוך { $total } של <res>זיכרון</res>.
head-disk-silent = { $count ->
    [one] <res>הדיסק { $drive }</res> עסוק כבר שנייה אחת בלי לסיים אף בקשה.
    [two] <res>הדיסק { $drive }</res> עסוק כבר שתי שניות בלי לסיים אף בקשה.
   *[other] <res>הדיסק { $drive }</res> עסוק כבר { $count } שניות בלי לסיים אף בקשה.
}
head-disk-plain = <res>הדיסק { $drive }</res> עסוק { $pct } מהזמן.
head-disk-fast = <res>הדיסק { $drive }</res> עסוק { $pct } מהזמן ועונה מהר: { $latency } לכל בקשה.
head-disk-normal = <res>הדיסק { $drive }</res> עסוק { $pct } מהזמן. זה רגיל.
head-disk = <res>הדיסק { $drive }</res> עסוק { $pct } מהזמן. כל בקשה נמשכת { $latency }.
head-network-full = <res>{ $name }</res>: עוברים { $speed } מתוך { $limit }.
head-network-loss = <res>{ $name }</res>: החיבור לא יציב, { $pct } מהנתונים נשלחו שוב.
head-network = <res>{ $name }</res>: מתקבלים { $down } ונשלחים { $up }.
head-graphics-memory = <res>{ $name }</res>: הזיכרון כמעט מלא, { $size } מתוך { $total } בשימוש.
head-graphics-normal = <res>{ $name }</res>: עומס של { $pct }. זה רגיל.
head-graphics = <res>{ $name }</res>: עומס של { $pct }.
head-missing = אין כרגע מדידה של <res>{ $name }</res>.

## The lines in the charts (proof.md 11).

line-busy = עמוס מאוד מכאן ומעלה
line-low = כמעט מלא מכאן ומעלה
line-slow = איטי מכאן ומעלה: { $limit }
line-full = נחשב מלא מכאן ומעלה: { $limit }

## The processes inside an app (proof.md 12).

role-main = תהליך ראשי
row-window-more = { $count ->
    [one] { $title } ועוד אחד
    [two] { $title } ועוד שניים
   *[other] { $title } ועוד { $count }
}
row-more = { $count ->
    [one] עוד תהליך אחד
    [two] עוד שני תהליכים
   *[other] עוד { $count } תהליכים
}
