//! What the sources say to a person, in Arabic. They write English; whoever shows it asks for the other language here.

/// English and Arabic. `#` stands for a number.
const ALL: &[(&str, &str)] = &[
    // What they get to see
    (super::WORDS_SEEN, "يصله ما تكتبه وعنوان هذا الحاسوب على الإنترنت."),
    ("Wikipedia gets your words and this computer's internet address.", "تصل ويكيبيديا كلماتك وعنوان هذا الحاسوب على الإنترنت."),
    ("Wikimedia Commons gets your words and this computer's internet address. Its pictures are loaded from there too.", "تصل ويكيميديا كومنز كلماتك وعنوان هذا الحاسوب على الإنترنت، ومنها تُحمَّل صورها أيضًا."),
    ("Wiktionary gets the word and this computer's internet address.", "تصل ويكاموس الكلمة وعنوان هذا الحاسوب على الإنترنت."),
    ("Wikidata gets the name of what you ask about and this computer's internet address.", "يصل ويكي بيانات اسم ما تسأل عنه وعنوان هذا الحاسوب على الإنترنت."),
    ("It gets the position of a town, not your question, and this computer's internet address.", "يصله موقع مدينة لا سؤالك، وعنوان هذا الحاسوب على الإنترنت."),
    ("It gets which currencies you ask about, not your question, and this computer's internet address.", "يصله اسم العملات التي تسأل عنها لا سؤالك، وعنوان هذا الحاسوب على الإنترنت."),
    ("It gets your words and this computer's internet address. Its pictures are loaded from there too.", "يصله ما تكتبه وعنوان هذا الحاسوب على الإنترنت، ومنه تُحمَّل صوره أيضًا."),
    ("It gets your words and this computer's internet address. And it knows whose key it is.", "يصله ما تكتبه وعنوان هذا الحاسوب على الإنترنت، ويعرف صاحب المفتاح."),
    ("It gets your words and this computer's internet address. Its pictures are loaded from there too. And it knows whose key it is.", "يصله ما تكتبه وعنوان هذا الحاسوب على الإنترنت، ومنه تُحمَّل صوره أيضًا، ويعرف صاحب المفتاح."),
    ("The service you chose gets your words and this computer's internet address, and passes on only the words.", "تصل الخدمة التي اخترتها كلماتك وعنوان هذا الحاسوب على الإنترنت، ولا تمرّر إلا الكلمات."),
    (super::others::TELLS_CONTACT, "يصله ما تكتبه وعنوان التواصل الذي أعطيته وعنوان هذا الحاسوب على الإنترنت."),
    ("About ten reports a week by volunteers from many countries: background, no breaking news.", "نحو عشرة تقارير في الأسبوع يكتبها متطوعون من بلدان كثيرة: خلفيات لا أخبار عاجلة."),
    // What they wait for
    ("It needs a key of your own, or a service that has one.", "يحتاج إلى مفتاح خاص بك أو إلى خدمة لديها مفتاح."),
    ("It only answers programs that name a contact. Add a web or email address of yours in the settings to use it.", "لا يجيب إلا برنامجًا يذكر عنوان تواصل. أضف عنوان موقع أو بريد لك في الإعدادات لاستخدامه."),
    // What went wrong
    (super::CHANGED, "جاء جوابه بشكل غير معروف هنا."),
    ("It had nothing for this.", "ليس لديه شيء عن هذا."),
    ("It is too busy right now.", "هو مشغول جدًا الآن."),
    ("It is asked too often right now.", "يُسأل كثيرًا الآن."),
    ("It is still busy with an earlier question.", "ما زال مشغولًا بسؤال سابق."),
    ("It took too long to answer.", "تأخر في الجواب."),
    ("It asked to be left alone for a second.", "طلب أن يُترك ثانية."),
    ("It asked to be left alone for # seconds.", "طلب أن يُترك # ثانية."),
    ("It asked to be left alone for # minutes.", "طلب أن يُترك # دقيقة."),
    ("It was asked often just now. It can be asked again in a second.", "سُئل كثيرًا قبل قليل. يمكن سؤاله بعد ثانية."),
    ("It was asked often just now. It can be asked again in # seconds.", "سُئل كثيرًا قبل قليل. يمكن سؤاله بعد # ثانية."),
    ("It was asked often just now. It can be asked again in # minutes.", "سُئل كثيرًا قبل قليل. يمكن سؤاله بعد # دقيقة."),
    ("It couldn't be reached.", "تعذّر الوصول إليه."),
    ("It couldn't prove who it is.", "لم يستطع إثبات هويته."),
    ("Its address wasn't found.", "لم يُعثر على عنوانه."),
    ("Its answer broke off.", "انقطع جوابه."),
    ("Its answer was too large.", "كان جوابه أكبر من اللازم."),
    ("It didn't let us in.", "لم يسمح لنا بالدخول."),
    ("It has nothing at this address any more.", "لم يعد لديه شيء في هذا العنوان."),
    ("It answered with an error (#).", "أجاب بخطأ (#)."),
    ("It moved to another address.", "انتقل إلى عنوان آخر."),
    ("It leads from one address to the next.", "يقود من عنوان إلى آخر."),
    ("It leads to an address that isn't allowed.", "يقود إلى عنوان غير مسموح به."),
    ("The search was stopped.", "أُوقف البحث."),
    ("Nothing outside is asked here.", "لا يُسأل أحد خارج هذا الحاسوب هنا."),
    ("The forecast is missing.", "التوقعات غير متوفرة."),
    ("It changes once a day, so it is no price to trade by.", "يتغير مرة في اليوم، فلا يصلح سعرًا للتداول."),
];
const UNREAD: (&str, &str) = ("Its terms have to be read first: ", "يجب أن تُقرأ شروطه أولًا: ");
const UNKNOWN_TOWN: (&str, &str) = ("It doesn't know a town called ", "لا يعرف مدينة اسمها ");

/// A sentence of a source as the person reads it. One that isn't known here stays as it is.
pub fn says(text: &str, arabic: bool) -> String {
    if !arabic {
        return text.into();
    }
    for (english, in_arabic) in [UNREAD, UNKNOWN_TOWN] {
        if let Some(rest) = text.strip_prefix(english) {
            return format!("{in_arabic}{rest}");
        }
    }
    let is_digit = |c: char| c.is_ascii_digit();
    let number: String = text.chars().skip_while(|c| !is_digit(*c)).take_while(|c| is_digit(*c)).collect();
    let key = if number.is_empty() { text.to_string() } else { text.replacen(&number, "#", 1) };
    ALL.iter().find(|a| a.0 == key).map_or_else(|| text.into(), |a| a.1.replace('#', &number))
}
