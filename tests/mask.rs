mod common;

use common::*;
use cotx::mask;

fn secrets() -> Vec<(String, String)> {
    let tail = "a1B2c3D4".repeat(5);
    let pem_open = ["-----BEGIN RSA ", "PRIVATE KEY-----"].concat();
    let pem_close = ["-----END RSA ", "PRIVATE KEY-----"].concat();
    let keys = [
        format!("sk-{tail}"),
        format!("sk-ant-api03-{tail}"),
        format!("ghp_{tail}"),
        format!("github_pat_{tail}"),
        format!("AKIA{}", "ABCD1234".repeat(2)),
        format!("xoxb-{tail}"),
        format!("AIza{tail}"),
        format!("eyJ{tail}.eyJ{tail}.{tail}"),
        format!("{pem_open}\n{tail}\n{tail}\n{pem_close}"),
        format!("{pem_open}\n{tail}"),
    ];
    let mut cases = Vec::new();
    for key in keys {
        cases.push((format!("use {key} now"), key.clone()));
        cases.push((format!("คีย์{key}"), key));
    }
    let value = ["Zq9", "xW7", "-pL"].concat();
    for before in [
        "Bearer ",
        "password=",
        "password: ",
        "PASSWORD = \"",
        "passwd='",
        "DB_PASSWORD=",
        "token: ",
        "CLICKUP_TOKEN_MAIN=",
        "\"client_secret\": \"",
        "api key: ",
        "api_key=",
        "apikey:",
        "API-KEY = ",
        "รหัสผ่าน: ",
        "รหัสผ่านใหม่=",
        "https://x.test/a?token=",
        "https://user:",
    ] {
        let after = if before.ends_with("user:") {
            "@host/a"
        } else {
            ""
        };
        cases.push((format!("{before}{value}{after}"), value.clone()));
    }
    cases.push((format!("password: {}", "48151623"), "48151623".to_string()));
    cases.push((format!("password=\"two {value}\""), format!("two {value}")));
    cases
}

#[test]
fn the_value_after_a_label_must_look_like_a_secret() {
    for (text, masked) in [
        ("token: ab12cd34", "token: [masked]"),
        ("token: ab12cd34ครับ", "token: [masked]ครับ"),
        (
            "secret: abcdefghijklmnopqrst แล้ว",
            "secret: [masked abc…] แล้ว",
        ),
        ("api key: Q1w2E3r4 ใช้แล้ว", "api key: [masked] ใช้แล้ว"),
        ("password: abcd", "password: [masked]"),
        ("password: Abc1;xyz9", "password: [masked]"),
        ("password: ab,cdef then", "password: [masked] then"),
        ("password=abc1&user=bob", "password=[masked]"),
        ("รหัสผ่าน: fewer", "รหัสผ่าน: [masked]"),
        ("secret = 'ab12cd34'", "secret = '[masked]'"),
    ] {
        assert_eq!(mask(text).unwrap(), masked, "{text}");
    }
}

#[test]
fn keys_are_hidden_and_masking_twice_changes_nothing() {
    for (text, secret) in secrets() {
        let once = mask(&text).unwrap();
        assert!(once.contains("[masked"), "{text} -> {once}");
        assert!(!once.contains(&secret), "{text} -> {once}");
        assert_eq!(mask(&once).unwrap(), once, "{text}");
    }
}

#[test]
fn ordinary_text_is_left_alone() {
    for text in [
        "fix the menu; the token is refreshed daily and the secret sauce is patience",
        "Bearer authentication is used",
        "commit 3f786850e387550fdab836ed7e6dc881de23001b",
        "id 550e8400-e29b-41d4-a716-446655440000",
        "max_tokens: 4096, total tokens = 1,250,000 and price 12.50",
        "https://example.test/a/b?page=2 and http://localhost:3000/x@y",
        "C:/work/shop/keys/token.txt src/secret/password.rs",
        "task-force-abcdefghijklmnopqrstuvwxyz",
        "password: null, token: none, secret=true",
        "token: ประหยัดลง",
        "token: fewer",
        "token: ใช้น้อยลง 30% จากรอบก่อน",
        "Each token: about four characters of English text",
        "Token: refresh flow is broken, the secret: keep prompts short",
        "api key: ยังไม่ได้ใส่",
        "api key: rotation is planned",
        "secret: abcdefghijklmnopqrs",
        "token: ab12cd3",
        "password: abc",
        "password: ต้องเปลี่ยน",
        "รหัสผ่าน: ยาวอย่างน้อยแปดตัว",
        "รหัสผ่านต้องเปลี่ยนทุกเดือน และ สวัสดี",
        "-----BEGIN PUBLIC KEY-----",
        "",
    ] {
        assert_eq!(mask(text).unwrap(), text);
    }
}

#[test]
fn nothing_reaches_the_file_unmasked() {
    let bench = Bench::new();
    let value = ["Zq9", "xW7", "Unique"].concat();
    let secret: &'static str = format!("password={value}").leak();
    let path: &'static str = format!("a/token={value}").leak();
    let id = bench
        .succeeds(&[
            "issue", "--as", "ORC", "--to", "WEB", "--in", path, "--title", secret, "--uat",
            secret, "--body", secret,
        ])
        .split(' ')
        .next()
        .unwrap()
        .to_string();
    bench.succeeds(&["accept", &id, "--as", "WEB"]);
    bench.succeeds(&["deliver", &id, "--as", "WEB", "--saw", secret]);
    bench.succeeds(&[
        "log", "--as", "WEB", "--in", path, "--kind", "fact", "--title", secret, "--body", secret,
    ]);
    bench.succeeds(&[
        "set",
        "rule:WEB/x",
        "--as",
        "WEB",
        "--in",
        path,
        "--title",
        secret,
        "--body",
        secret,
    ]);
    let bytes = std::fs::read(&bench.db).unwrap();
    let held = |needle: &str| {
        bytes
            .windows(needle.len())
            .any(|part| part.eq_ignore_ascii_case(needle.as_bytes()))
    };
    assert!(held("password=[masked]"));
    assert!(!held(&value));
    assert!(!held("xW7"));
}

#[test]
fn a_long_hidden_value_shows_its_first_three_characters_unless_it_is_a_password() {
    let tail = "a1B2".repeat(6);
    let token = format!("ghp_{tail}");
    let pem = [
        "-----BEGIN ",
        "PRIVATE KEY-----\n",
        &tail,
        "\n-----END PRIVATE KEY-----",
    ]
    .concat();
    for (text, masked) in [
        (token.clone(), "[masked ghp…]".to_string()),
        (format!("token: {tail}"), "token: [masked a1B…]".to_string()),
        (format!("Bearer {tail}"), "Bearer [masked a1B…]".to_string()),
        (
            format!("token: {}", &tail[..19]),
            "token: [masked]".to_string(),
        ),
        (
            format!("password: {tail}"),
            "password: [masked]".to_string(),
        ),
        (
            format!("https://u:{tail}@host"),
            "https://u:[masked]@host".to_string(),
        ),
        (pem, "[masked]".to_string()),
    ] {
        let once = mask(&text).unwrap();
        assert_eq!(once, masked, "{text}");
        assert_eq!(mask(&once).unwrap(), once, "{text}");
    }
}
