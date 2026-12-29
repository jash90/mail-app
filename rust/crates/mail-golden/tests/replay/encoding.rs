use mail_kernel::encoding::{
    base64_decode, base64_encode, base64_url_encode, decode_html_entities, fix_text_encoding,
};
use serde_json::json;

replay! { "encoding.json":
    fixes_text_encoding "fixTextEncoding" =>
        |replay| replay.run(|case| json!(fix_text_encoding(&case.text("str"))));

    decodes_base64 "base64Decode" =>
        |replay| replay.run(|case| json!(base64_decode(&case.text("data"))));

    encodes_base64 "base64Encode" =>
        |replay| replay.run(|case| json!(base64_encode(&case.text("str"))));

    encodes_url_safe_base64 "base64UrlEncode" =>
        |replay| replay.run(|case| json!(base64_url_encode(&case.text("str"))));

    decodes_html_entities "decodeHtmlEntities" => |replay| replay
        .differs("half of a surrogate pair", "a\u{fffd}b")
        .differs("surrogate pair the wrong way round", "\u{fffd}\u{fffd}")
        .differs("surrogate pair torn apart", "\u{fffd} \u{fffd}")
        .differs("above the last code point", "a \u{fffd} b")
        .differs("number too big for any integer", "a \u{fffd} \u{fffd} b")
        .run(|case| json!(decode_html_entities(&case.text("text"))));
}
