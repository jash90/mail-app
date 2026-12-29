//! The styles of the page and of a mail in it.

/// Around the mails: spacing and the line below each message, with the sizes
/// and colours of the current app. The host of a mail makes no box of its own:
/// a mail may restyle it, and a fixed position would empty the box around it.
pub const PAGE: &str = "\
:root{color-scheme:dark}\
html{-webkit-text-size-adjust:100%}\
html,body{margin:0;padding:0;background:#000}\
body{font-family:-apple-system,system-ui,sans-serif;padding:12px 0 24px}\
.message{padding:16px;margin-bottom:20px}\
.box{contain:layout paint;overflow:hidden}\
.box>div{display:contents}\
.meta{display:flex;align-items:center;gap:6px;margin-top:8px;font-size:12px;line-height:16px;color:#99a1af}\
.mine .meta{justify-content:flex-end;color:#c6d2ff}\
.badge{font-size:9px;line-height:13px;font-weight:600;padding:2px 6px;border-radius:4px}\
.newsletter{color:#a3b3ff;background:rgba(49,44,133,.6)}\
.auto-reply{color:#ffd230;background:rgba(123,51,6,.6)}";

/// Inside a mail: `wrapHtml` of the current app, with `.mail` in place of the
/// `html` and `body` elements that a shadow tree does not have.
pub const MAIL: &str = "\
*{margin:0;padding:0;box-sizing:border-box;color:#ffffff !important;background-color:#000000 !important}\
.mail{background-color:#000000 !important;font-family:-apple-system,system-ui,sans-serif;font-size:15px;line-height:1.5;word-wrap:break-word;overflow-wrap:break-word}\
a{color:#818cf8 !important}\
img{max-width:100%;height:auto;background-color:transparent !important}\
pre{white-space:pre-wrap;font-family:inherit}\
blockquote{border-left:3px solid #4b5563;padding-left:12px;margin:8px 0;color:#9ca3af !important}";
