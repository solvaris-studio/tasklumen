<p align="center"><img src="assets/logo/app.svg" width="96" height="96" alt="הסמל של Tasklumen"></p>

<h1 align="center">Tasklumen</h1>

<p align="center" dir="rtl"><b>מנהל משימות ל־Windows שאומר לכם למה המחשב איטי.</b></p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/badge/Download-for_Windows-5CC8FF?style=for-the-badge&logoColor=black" alt="הורדה ל־Windows"></a>
  <a href="https://tasklumen.pages.dev/he/"><img src="https://img.shields.io/badge/Website-tasklumen.pages.dev-434F48?style=for-the-badge" alt="האתר: tasklumen.pages.dev"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.ru.md">Русский</a> · <b>עברית</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="docs/images/he/now.webp" width="800" alt="הדף הראשון: המעבד עסוק ב־88%, התוכנה Lanternfish Video משתמשת ב־82%, וכפתור שמבקש ממנה להיסגר"></p>

<div dir="rtl">

Tasklumen מתחיל במסקנה: משפט אחד פשוט על מה שמאט את המחשב, ההוכחה לכך ומה אפשר לעשות. המספרים נמצאים במרחק לחיצה. התוכנה מציעה ואתם מחליטים: היא אף פעם לא סוגרת ולא משנה דבר מיוזמתה.

> **עוד לא חתומה.** לקבצים עוד אין חתימה דיגיטלית: אם Smart App Control מופעל אצלכם ב־Windows 11, היא כנראה [לא תיפתח](#התקנה).

## מה היא עושה

- **אומרת מה קורה.** זיכרון מלא, דיסק שלא עומד בקצב, מעבד שמאט בגלל חום או עדכון ברקע. כשאין סיבה ברורה, היא אומרת גם את זה.
- **מסתכלת אחורה.** מה האט את המחשב לפני עשר דקות, או ביום שלישי? רואים כל פעם שמשהו האט אותו, ומה Tasklumen אמרה אז.
- **כוללת את כל הדפים של מנהל המשימות:** תהליכים, ביצועים, היסטוריית תוכנות, תוכנות שעולות עם Windows, משתמשים, פרטים ושירותים.
- **מוצאת מי אשם** בקובץ או בתיקייה שלא נסגרים, או מי משתמש בפורט ברשת.
- **שואלת לפני שהיא סוגרת.** קודם "לבקש להיסגר", ו"סיום משימה" אומר מה יאבד.
- **נשארת במחשב שלכם.** ההיסטוריה של 30 הימים שייכת לכם: בהגדרות אפשר לכבות אותה או למחוק אותה. ערך שאי אפשר לקרוא מוצג כחסר ולא כאפס, ולא מותקן שום דרייבר.

</div>

<p align="center">
  <img src="docs/images/he/processes.webp" width="32%" alt="תהליכים, עם פס שמראה את הזיכרון של כל תוכנה">
  <img src="docs/images/he/performance.webp" width="32%" alt="הביצועים בדקה האחרונה">
  <img src="docs/images/he/history.webp" width="32%" alt="כמה השתמשה כל תוכנה בשבעת הימים האחרונים">
</p>
<p align="center" dir="rtl"><sub>התמונות הן ממצב ההדגמה: מחשב מומצא עם תוכנות מומצאות.<br><a href="https://tasklumen.pages.dev/he/#demo">לנסות בדפדפן</a></sub></p>

<div dir="rtl">

<details>
<summary><b>כל השאר</b></summary>

- **Ctrl+K** מוצא תוכנה, דף, שירות או פקודה לפי חלק מהשם. גם כל שאר החלון עובד במקלדת: Tab, חצים ו־Enter.
- **עומדת במקום כשרוצים לקרוא.** בהגדרות קובעים כל כמה זמן המספרים מתחלפים, או עוצרים אותם. F5 מודד מיד.
- **נשארת ליד השעון**, אם רוצים: הסמל מראה כמה המעבד עסוק, ונדלק כשמשהו מאט את המחשב. לחיצה מראה מה זה בלי לפתוח את כל החלון, וכך גם Ctrl+Alt+Esc. היא גם יכולה לעלות עם Windows.
- **וידג'ט** מציג את אותו הדבר מעל שאר החלונות, אם מפעילים אותו: קטן, בינוני או גדול, בכל מקום שגוררים אותו אליו.
- **עונה גם בטרמינל:** ‏`tl why` מדפיס את אותו משפט, `tl history` מה האט את המחשב קודם, `tl ps` מי משתמש הכי הרבה עכשיו, ו־`--json` נותן כל אחד מהם לסקריפט. הפירוט ב[מסמך שורת הפקודה](docs/COMMAND_LINE.md).
- **עונה לעוזר ה־AI שלכם**, אם מרשים: `tl mcp` מחבר עוזר שתומך ב־Model Context Protocol, ואפשר לשאול אותו למה המחשב איטי. זו קריאה בלבד, והיא כבויה עד שמפעילים אותה.
- **מקליטה דקה אחת** כשהמחשב מרגיש איטי והסיבה לא ברורה. שומרים אותה כקובץ למי שעוזר לכם. שמות התוכנות לא מופיעים בקובץ, ושום דבר לא נשלח.
- **מפעילה ועוצרת שירותים**, ומשנה תוכנות שעולות אצל כל המשתמשים, בעותק שהותקן לכולם. זה עובר דרך השירות האופציונלי של Tasklumen, אחרי אישור אחד של Windows שתקף עד שסוגרים את התוכנה.
- **נפתחת ב־Ctrl+Shift+Esc**, אם רוצים: בעותק שהותקן לכולם אפשר לבחור בהגדרות ש־Windows יפתח את Tasklumen במקום מנהל המשימות.
- **תשע שפות:** עברית, אנגלית, גרמנית, ספרדית, צרפתית, פורטוגזית, רוסית, סינית ויפנית, לפי שפת התצוגה של Windows. בעברית החלונות מימין לשמאל.

</details>

## התקנה

Tasklumen מיועדת ל־Windows 11 ול־Windows 10 22H2, ל־x64 ול־ARM64. הבדיקות האוטומטיות רצות על Windows 11 ועל Windows Server 2025. ב־Windows 10 עוד אף אחד לא בדק אותה; אם ניסיתם שם, [ספרו לנו](https://github.com/solvaris-studio/tasklumen/issues) איך היה.

**אם Smart App Control מופעל, Tasklumen כנראה לא תיפתח**, כי לתוכנות עוד אין חתימה דיגיטלית. ב־Windows 11 אי אפשר להחריג תוכנה אחת. חכו לגרסה חתומה, ואל תכבו את ההגנה בשבילנו. במחשבים אחרים Windows מזהיר בהפעלה הראשונה: אם הורדתם את הקובץ מדף הגרסאות שלנו ואתם רוצים להמשיך, בוחרים *מידע נוסף* ואז *הפעל בכל זאת*.

מורידים את תוכנית ההתקנה או את קובץ ה־ZIP הנייד מ[דף הגרסה החדשה ביותר](https://github.com/solvaris-studio/tasklumen/releases/latest). ההתקנה היא לכל המשתמשים, או רק לכם בלי הרשאות מנהל. אם הסכמתם, Tasklumen מחפשת גרסה חדשה פעם ביום, ומתקינה אותה רק כשלוחצים על "התקנה". באנגלית: [ההפעלה הראשונה](docs/INSTALL.md#the-first-start), [איך בודקים הורדה](docs/INSTALL.md#check-a-download), [איך מסירים](docs/INSTALL.md#remove-it) ו[מדיניות החתימה](CODE_SIGNING.md).

## לבנות בעצמכם

ההוראות ב[דף באנגלית](README.md#build-it). עוד מסמכים: [ארכיטקטורה](docs/ARCHITECTURE.md), [תרומה לקוד](CONTRIBUTING.md), [אבטחה](SECURITY.md) ו[פרטיות](PRIVACY.md).

רוב הקוד נכתב בעזרת כלי AI. אדם אחד מחליט מה נכנס ואחראי לזה. כל שינוי חייב לעבור בדיקות אוטומטיות לפני שהוא נכנס.

## רישיון

[MIT](LICENSE-MIT) או [Apache-2.0](LICENSE-APACHE), לבחירתכם. התיקייה `vendor/` מכילה עותקים שהשתנו של שני רכיבים של GPUI Fast, מאת Longbridge ו־Zed Industries; פירוט ב־[vendor/README.md](vendor/README.md).

Tasklumen הוא פרויקט עצמאי ואינו קשור ל־Microsoft. ‏Microsoft ו־Windows הם סימנים מסחריים של קבוצת Microsoft.

</div>

<!-- solvaris-links:start -->

---

<p align="center" dir="rtl">
  <b>נוצר על ידי Solvaris</b><br>
  <a href="https://solvaris-website.pages.dev/he/">עוד אפליקציות, משחקים ותוספים</a>
</p>

<p align="center">
  <a href="https://www.youtube.com/@solvaris-studio"><img src="https://img.shields.io/badge/YouTube-FF0000?logo=youtube&amp;logoColor=white" alt="YouTube"></a>
  <a href="https://www.instagram.com/sol.varis/"><img src="https://img.shields.io/badge/Instagram-E4405F?logo=instagram&amp;logoColor=white" alt="Instagram"></a>
  <a href="https://www.tiktok.com/@solvaris1"><img src="https://img.shields.io/badge/TikTok-000000?logo=tiktok&amp;logoColor=white" alt="TikTok"></a>
</p>

<p align="center" dir="rtl">
  הפרויקט חינמי. אם הוא עוזר לכם, אפשר לתמוך בפיתוח שלו:
</p>

<p align="center">
  <a href="https://ko-fi.com/solvaris1"><img src="https://img.shields.io/badge/Ko--fi-FF5E5B?logo=kofi&amp;logoColor=white" alt="Ko-fi"></a>
  <a href="https://buymeacoffee.com/solvaris"><img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-FFDD00?logo=buymeacoffee&amp;logoColor=black" alt="Buy Me a Coffee"></a>
  <a href="https://www.patreon.com/c/Solvaris"><img src="https://img.shields.io/badge/Patreon-FF424D?logo=patreon&amp;logoColor=white" alt="Patreon"></a>
</p>

<!-- solvaris-links:end -->
