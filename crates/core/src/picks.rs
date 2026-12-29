//! What can be put in without having been copied: emoji, kaomoji and symbols.
use crate::search::fold;
use std::sync::OnceLock;

/// The text that is put in, and the words that find it.
pub type Pick = (&'static str, &'static str);

/// What the panel under Win+V shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Board {
    #[default]
    Copied,
    Emoji,
    Kaomoji,
    Symbols,
}

impl Board {
    pub const ALL: [Board; 4] = [Board::Copied, Board::Emoji, Board::Kaomoji, Board::Symbols];
    /// How many stand next to each other.
    pub fn cols(self) -> usize {
        match self {
            Board::Kaomoji => 4,
            _ => 14,
        }
    }
    /// Everything it offers, each with the words that find it.
    pub fn all(self) -> &'static [Pick] {
        match self {
            Board::Copied => &[],
            Board::Emoji => emoji(),
            Board::Kaomoji => KAOMOJI,
            Board::Symbols => symbols(),
        }
    }
    /// What fits a query, and how many in front were used lately. Every word of the query has to be the
    /// beginning of a word; without a query the latest come first and the whole list follows.
    pub fn find(self, query: &str, used: &[String]) -> (Vec<Pick>, usize) {
        let words: Vec<String> = query.split_whitespace().map(folded).collect();
        if words.is_empty() {
            let mut v: Vec<Pick> = used.iter().filter_map(|u| self.all().iter().find(|p| p.0 == u.as_str())).copied().take(self.cols()).collect();
            let recent = v.len();
            v.extend_from_slice(self.all());
            return (v, recent);
        }
        let fits = |p: &&Pick| {
            let of = folded(p.1);
            words.iter().all(|w| p.0 == w || of.split_whitespace().any(|o| o.starts_with(w.as_str())))
        };
        (self.all().iter().filter(fits).copied().collect(), 0)
    }
}

fn folded(t: &str) -> String {
    t.chars().map(fold).collect()
}

/// Names from Unicode CLDR, taken from the `emoji` package of Python.
fn emoji() -> &'static [(&'static str, &'static str)] {
    static LIST: OnceLock<Vec<(&str, &str)>> = OnceLock::new();
    LIST.get_or_init(|| include_str!("emoji.txt").lines().filter_map(|l| l.split_once('\t')).collect())
}

/// Symbols in the groups they are looked for in: the words for all of a group, then each sign with its own.
const SYMBOLS: &[(&str, &str)] = &[
    ("punctuation dau cau", "… ellipsis|— em dash|– en dash|· middle dot|• bullet|‣ triangle bullet|« guillemet left quote|» guillemet right quote|“ left quote|” right quote|‘ left single quote|’ right single quote|„ low quote|‹ single left|› single right|¿ inverted question|¡ inverted exclamation|§ section|¶ paragraph|† dagger|‡ double dagger|‰ per mille|′ prime|″ double prime|⁂ asterism|※ reference"),
    ("arrow mui ten", "← left|→ right|↑ up|↓ down|↔ left right|↕ up down|↖ up left|↗ up right|↘ down right|↙ down left|⇐ double left|⇒ double right implies|⇑ double up|⇓ double down|⇔ double left right equivalent|↩ return hook|↪ hook right|↵ enter|⇧ shift|⇥ tab|↺ undo anticlockwise|↻ redo clockwise|➜ heavy|➤ pointer"),
    ("math toan", "± plus minus|× multiply times nhan|÷ divide chia|≠ not equal khac|≈ almost approximately xap xi|≡ identical|≤ less or equal|≥ greater or equal|≪ much less|≫ much greater|∞ infinity vo cuc|√ square root can|∛ cube root|∑ sum tong|∏ product|∫ integral tich phan|∂ partial|∆ delta change|∇ nabla|∈ element of|∉ not element|⊂ subset|⊃ superset|∪ union hop|∩ intersection giao|∅ empty set rong|∀ for all|∃ exists|¬ not|∧ and|∨ or|⊕ xor circled plus|∝ proportional|∠ angle goc|⊥ perpendicular vuong goc|∥ parallel song song|° degree do|µ micro|½ half|⅓ third|¼ quarter|¾ three quarters|⅔ two thirds|% percent phan tram"),
    ("currency money tien", "₫ dong vnd|$ dollar|€ euro|£ pound|¥ yen yuan|₩ won|₹ rupee|₽ ruble|฿ baht|₱ peso|₺ lira|₴ hryvnia|₪ shekel|₿ bitcoin|¢ cent|¤ generic"),
    ("greek hy lap", "α alpha|β beta|γ gamma|δ delta|ε epsilon|ζ zeta|η eta|θ theta|λ lambda|μ mu|ν nu|ξ xi|π pi|ρ rho|σ sigma|τ tau|φ phi|χ chi|ψ psi|ω omega|Γ capital gamma|Δ capital delta|Θ capital theta|Λ capital lambda|Π capital pi|Σ capital sigma|Φ capital phi|Ψ capital psi|Ω capital omega ohm"),
    ("superscript subscript chi so", "¹ one up|² squared two up|³ cubed three up|⁴ four up|ⁿ n up|₀ zero down|₁ one down|₂ two down|₃ three down|₄ four down"),
    ("mark sign ky hieu", "© copyright|® registered|™ trademark|℠ service mark|№ number numero|℃ celsius|℉ fahrenheit|⌘ command|⌥ option|⌃ control|⌫ backspace|⎋ escape|✓ check tick dung|✔ heavy check|✗ cross sai|✘ heavy cross|☐ box unchecked|☑ box checked|☒ box crossed"),
    ("shape hinh", "■ black square|□ white square|▪ small square|▲ triangle up|△ white triangle up|▼ triangle down|▽ white triangle down|◆ black diamond|◇ white diamond|● black circle|○ white circle|◎ bullseye|◉ fisheye|★ black star sao|☆ white star sao|✦ four point star|✧ white four point star|❤ heart tim|♡ white heart tim|♠ spade|♣ club|♥ heart suit|♦ diamond suit|♪ note nhac|♫ notes nhac|☼ sun|☾ moon"),
    ("line box duong ke", "─ horizontal|│ vertical|┌ corner top left|┐ corner top right|└ corner bottom left|┘ corner bottom right|├ tee right|┤ tee left|┬ tee down|┴ tee up|┼ cross|═ double horizontal|║ double vertical|█ full block|▓ dark shade|▒ medium shade|░ light shade"),
];

fn symbols() -> &'static [(&'static str, &'static str)] {
    static LIST: OnceLock<Vec<(&str, &str)>> = OnceLock::new();
    static WORDS: OnceLock<Vec<(&str, String)>> = OnceLock::new();
    LIST.get_or_init(|| {
        let words = WORDS.get_or_init(|| SYMBOLS.iter().flat_map(|(group, all)| all.split('|').filter_map(move |s| s.split_once(' ').map(|(sign, own)| (sign, format!("{own} {group}"))))).collect());
        words.iter().map(|(s, w)| (*s, w.as_str())).collect()
    })
}

const KAOMOJI: &[(&str, &str)] = &[
    (":)", "smile happy cuoi vui"),
    (":D", "laugh happy cuoi"),
    (";)", "wink nhay mat"),
    (":P", "tongue le luoi"),
    (":(", "sad buon"),
    (":'(", "cry khoc"),
    ("^_^", "happy smile vui cuoi"),
    ("^^", "happy smile vui cuoi"),
    ("(^_^)", "happy smile vui cuoi"),
    ("(^▽^)", "happy laugh vui"),
    ("(≧▽≦)", "happy excited laugh vui"),
    ("(＾◡＾)", "happy gentle vui"),
    ("(◕‿◕)", "happy cute vui"),
    ("(｡◕‿◕｡)", "happy cute vui de thuong"),
    ("(✿◠‿◠)", "happy flower vui hoa"),
    ("ヽ(^o^)ノ", "joy cheer hooray hoan ho"),
    ("\\(^o^)/", "joy cheer hooray hoan ho"),
    ("(ﾉ◕ヮ◕)ﾉ*:･ﾟ✧", "magic sparkle joy"),
    ("(｡♥‿♥｡)", "love heart yeu tim"),
    ("(♡°▽°♡)", "love heart yeu tim"),
    ("(づ￣ ³￣)づ", "kiss hug hon om"),
    ("(っ◔◡◔)っ ♥", "hug love om yeu"),
    ("(づ｡◕‿‿◕｡)づ", "hug om"),
    ("(￣▽￣)", "smug relaxed cuoi"),
    ("(¬‿¬)", "smirk sly cuoi deu"),
    ("( ͡° ͜ʖ ͡°)", "lenny smirk cuoi deu"),
    ("¯\\_(ツ)_/¯", "shrug whatever khong biet nhun vai"),
    ("(・_・;)", "nervous sweat lo"),
    ("(；￣Д￣)", "nervous shock lo"),
    ("(⊙_⊙)", "surprised stare ngac nhien"),
    ("(O_O)", "surprised ngac nhien"),
    ("(°ロ°) !", "shock surprised soc"),
    ("(・・?)", "confused question boi roi hoi"),
    ("(¬_¬)", "annoyed side eye chan"),
    ("(－_－) zzZ", "sleep ngu"),
    ("(-_-)", "tired bored met chan"),
    ("(╥﹏╥)", "cry sad khoc buon"),
    ("(T_T)", "cry sad khoc buon"),
    ("(ಥ﹏ಥ)", "cry sad khoc buon"),
    ("(｡•́︿•̀｡)", "sad pout buon"),
    ("(っ˘̩╭╮˘̩)っ", "sad hug buon om"),
    ("ಠ_ಠ", "disapproval stare nhin"),
    ("(╬ Ò﹏Ó)", "angry gian tuc"),
    ("(ง'̀-'́)ง", "fight determined co len"),
    ("(ง •̀_•́)ง", "fight determined co len"),
    ("(•̀ᴗ•́)و", "determined yes co len"),
    ("(╯°□°)╯︵ ┻━┻", "table flip angry lat ban gian"),
    ("┬─┬ ノ( ゜-゜ノ)", "table back calm dat ban"),
    ("(•_•) ( •_•)>⌐■-■ (⌐■_■)", "cool glasses ngau"),
    ("(⌐■_■)", "cool glasses ngau kinh"),
    ("m(_ _)m", "sorry bow thanks xin loi cam on"),
    ("(人・∀・)", "thanks please cam on"),
    ("( ^_^)／", "hello bye wave chao"),
    ("(^_^)/~~", "bye wave tam biet"),
    ("(•‿•)", "smile cuoi"),
    ("ʕ•ᴥ•ʔ", "bear gau"),
    ("(=^･ω･^=)", "cat meo"),
    ("(^・ω・^)", "cat meo"),
    ("U・ᴥ・U", "dog cho"),
    (">゜)))彡", "fish ca"),
    ("／(･ × ･)＼", "rabbit tho"),
    ("(☞ﾟヮﾟ)☞", "point you chi"),
    ("☜(ﾟヮﾟ☜)", "point you chi"),
    ("( •̀ .̫ •́ )✧", "proud confident tu tin"),
    ("(๑˃ᴗ˂)ﻭ", "excited cheer phan khich"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_there_twice_or_without_words() {
        for b in &Board::ALL[1..] {
            let mut seen = std::collections::HashSet::new();
            for (text, words) in b.all() {
                assert!(!text.is_empty() && !words.trim().is_empty(), "{b:?}: {text}");
                assert!(seen.insert(*text), "{b:?}: {text} twice");
            }
            assert!(seen.len() > 50, "{b:?}");
        }
    }
    #[test]
    fn finds_by_the_beginning_of_words() {
        let found = |b: Board, q| b.find(q, &[]).0.iter().map(|p| p.0).collect::<Vec<_>>();
        assert_eq!(found(Board::Emoji, "grinning face")[0], "😀");
        assert!(found(Board::Emoji, "cười").contains(&"😂"));
        assert!(!found(Board::Emoji, "cat").contains(&"🏖️"), "not the middle of \"vacation\"");
        assert!(found(Board::Symbols, "mui ten").contains(&"→"));
        assert!(found(Board::Symbols, "₫").contains(&"₫"), "the sign finds itself");
        assert!(found(Board::Kaomoji, "shrug").contains(&"¯\\_(ツ)_/¯"));
        assert!(found(Board::Emoji, "zzzz nothing").is_empty());
    }
    #[test]
    fn the_latest_come_first() {
        let used: Vec<String> = ["→", "😂", "gone", "👍"].map(String::from).to_vec();
        let (v, recent) = Board::Emoji.find("", &used);
        assert_eq!((recent, v[0].0, v[1].0), (2, "😂", "👍"), "only those of this board");
        assert_eq!(v.len(), 2 + Board::Emoji.all().len());
        assert_eq!(Board::Emoji.find("joy", &used).1, 0);
        assert_eq!(Board::Copied.find("", &used), (vec![], 0));
    }
}
