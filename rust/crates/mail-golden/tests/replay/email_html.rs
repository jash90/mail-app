//! The page is built in another way than `wrapHtml` does it, but a mail has to
//! look the same, so the styles are compared.

use mail_kernel::html::{LinkTarget, PageMessage, thread_page};
use serde_json::{Value, json};
use std::collections::BTreeMap;

type Rules = BTreeMap<String, BTreeMap<String, String>>;

/// The declarations of each selector in the first style sheet after `start`.
fn rules(page: &str, start: &str) -> Rules {
    let (_, page) = page.split_once(start).expect("the start of the mail");
    let (_, page) = page.split_once("<style>").expect("a style sheet");
    let (sheet, _) = page.split_once("</style>").expect("the end of the style");
    let compact = |text: &str| text.split_whitespace().collect::<String>();
    let mut rules = Rules::new();
    for rule in sheet.split_terminator('}').filter(|it| it.contains('{')) {
        let (selector, declarations) = rule.split_once('{').expect("a rule");
        let declarations = declarations.split(';').filter_map(|it| it.split_once(':'));
        rules
            .entry(compact(selector))
            .or_default()
            .extend(declarations.map(|(name, value)| (compact(name), compact(value))));
    }
    rules
}

/// The styles of a mail as `wrapHtml` has them.
fn style_of_a_mail() -> Rules {
    let mail = PageMessage {
        html: "<p>Hej</p>",
        text: "",
        is_mine: false,
        is_newsletter: false,
        is_auto_reply: false,
        sent: "",
    };
    let mut style = rules(
        &thread_page(&[mail], LinkTarget::SameView),
        "<template shadowrootmode=\"open\">",
    );
    // A shadow tree has no `html` and no `body`
    let root = style.remove(".mail").expect("the root of the mail");
    style.insert("html,body".into(), root);
    // Text without HTML stands in a `pre`, which the app never shows
    let pre = style.get_mut("pre").expect("a rule for `pre`");
    assert_eq!(pre.remove("font-family").as_deref(), Some("inherit"));
    style
}

replay! { "emailHtml.json":
    keeps_the_style_of_a_mail "wrapHtml" => |replay| replay
        .map(|recorded| json!(rules(recorded.as_str().expect("a page"), "<head>")))
        .run(|_| -> Value { json!(style_of_a_mail()) });
}
