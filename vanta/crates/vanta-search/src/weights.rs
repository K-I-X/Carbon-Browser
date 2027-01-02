//! Every weight in the order of results, with its reason. A change is kept only when the fixed questions in `search-tests`
//! get better by it.
use serde::Serialize;

/// Something that moves a result. Each one gives a value, mostly from 0 to 1, that is multiplied by its weight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Factor {
    /// How much of what was asked is there at all.
    Words,
    /// How much of it is in the title.
    Title,
    /// The title, or a name of the thing, is what was asked and nothing else.
    Whole,
    /// How much of it is in one heading and not in the title.
    Heads,
    /// How often it is in the text, next to the text's length.
    Text,
    /// How close together.
    Close,
    Address,
    /// The site itself was asked for, and this is its front page.
    Official,
    Standing,
    Fresh,
    Language,
    Region,
    Near,
    /// A video for someone who wants one, steps for a how-to.
    Fits,
    /// The place an external source gave it.
    Order,
    /// More than one source found it.
    Agreed,
    /// The person's own weight for the site, -2 to 2.
    You,
    /// The lens, -10 to 10.
    Lens,
}

use Factor::*;

/// Weight, and what it means to the person in English and in Arabic: when it helps, and when it harms.
#[rustfmt::skip]
const ALL: &[(Factor, f64, [&str; 2], [&str; 2])] = &[
    // The most: a page that lacks a word rarely solves the task. Squared, so one of four words missing costs nearly half of it.
    (Words, 3.0, ["It has the words you asked for", "فيها الكلمات التي طلبتها"], ["Some of your words are missing", "تنقصها بعض كلماتك"]),
    // A title says what the whole page is about.
    (Title, 1.6, ["Your words are in its title", "كلماتك في عنوانها"], ["", ""]),
    // `kuwait` means the country before any page with Kuwait in a longer title.
    (Whole, 1.4, ["Its name is exactly what you asked for", "اسمها هو ما طلبته بالضبط"], ["", ""]),
    // A part of the page that is about it is worth more than mentions all over.
    (Heads, 0.9, ["One of its headings has your words", "كلماتك في أحد عناوينها الفرعية"], ["", ""]),
    (Text, 1.0, ["Its text is about your words", "نصها عن كلماتك"], ["", ""]),
    (Close, 0.8, ["Your words stand close together", "كلماتك متقاربة فيها"], ["", ""]),
    // Little: addresses are easy to fill with words.
    (Address, 0.3, ["Your words are in its address", "كلماتك في عنوان الموقع"], ["", ""]),
    // Above everything a text can earn: who types a name wants that site.
    (Official, 3.0, ["It is the official page of what you named", "هي الصفحة الرسمية لما سميته"], ["", ""]),
    // Enough to choose among equals, never enough to beat a better match.
    (Standing, 1.1, ["The page is well known and trusted", "الصفحة معروفة وموثوقة"], ["", ""]),
    // Counts only when the question asks for it, and then a lot.
    (Fresh, 1.6, ["It is recent", "هي حديثة"], ["", ""]),
    (Language, 0.8, ["It is in the language you asked in", "هي باللغة التي سألت بها"], ["It is in another language", "هي بلغة أخرى"]),
    (Region, 0.7, ["It is from your region", "هي من منطقتك"], ["It is about another country", "هي عن بلد آخر"]),
    (Near, 2.0, ["It is close by", "هو قريب"], ["", ""]),
    (Fits, 0.7, ["It is the kind of page this question needs", "هي من نوع الصفحات التي يحتاجها سؤالك"], ["", ""]),
    // A source with the whole web behind it knows more than its snippet shows. The first place weighs as much as half a match.
    (Order, 1.5, ["The source put it near the top", "وضعها المصدر في أعلى نتائجه"], ["", ""]),
    (Agreed, 0.5, ["More than one source found it", "وجدها أكثر من مصدر"], ["", ""]),
    // One step lifts a site over results that are somewhat better, two over nearly all.
    (You, 1.2, ["You show this site higher", "أنت ترفع هذا الموقع"], ["You show this site lower", "أنت تخفض هذا الموقع"]),
    // Ten is above everything, one is a nudge.
    (Lens, 0.6, ["Your lens lifts it", "عدستك ترفعها"], ["Your lens lowers it", "عدستك تخفضها"]),
];

impl Factor {
    fn row(self) -> &'static (Factor, f64, [&'static str; 2], [&'static str; 2]) {
        ALL.iter().find(|r| r.0 == self).unwrap_or(&ALL[0])
    }

    pub fn weight(self) -> f64 {
        self.row().1
    }

    /// Why it moved a result, in words. Empty when it says nothing.
    pub fn says(self, helps: bool, arabic: bool) -> &'static str {
        let (_, _, up, down) = self.row();
        (if helps { up } else { down })[usize::from(arabic)]
    }
}

/// From the same site, the third and every later result loses this much for each one above it, so no site fills the page.
pub const CROWD: f64 = 0.9;
pub const CROWD_FREE: usize = 2;

/// Days after which something counts half as fresh: news gets old in days, a manual in a year.
pub const NEWS_DAYS: f64 = 4.0;
pub const PAGE_DAYS: f64 = 200.0;
/// Kilometres after which a place counts half as near.
pub const NEAR_KM: f64 = 4.0;
/// A page nobody knows anything about.
pub const UNKNOWN_STANDING: f64 = 0.3;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_factor_has_a_weight_and_words_in_both_languages() {
        for (n, f) in [Words, Title, Whole, Heads, Text, Close, Address, Official, Standing, Fresh, Language, Region, Near, Fits, Order, Agreed, You, Lens].iter().enumerate() {
            assert_eq!(ALL[n].0, *f);
            assert!(f.weight() > 0.0 && !f.says(true, false).is_empty() && !f.says(true, true).is_empty());
            assert_eq!(f.says(false, false).is_empty(), f.says(false, true).is_empty());
        }
    }
}
