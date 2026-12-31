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

fn payment_and_service_keys() -> Vec<String> {
    let tail = "a1B2c3D4".repeat(5);
    let slack = ["https://hooks.slack", ".com/services/"].concat();
    vec![
        format!("sk_{}_{}", "live", &tail[..24]),
        format!("rk_{}_{}", "live", &tail[..24]),
        format!("sk_{}_{}", "test", &tail[..24]),
        format!("whsec_{}", &tail[..32]),
        format!("glpat-{}", &tail[..20]),
        format!("npm_{}", &tail[..36]),
        format!("pypi-AgEIcHlwaS5vcmc{tail}"),
        format!("sk-ant-{}", &tail[..10]),
        format!("SG.{}.{}{}", &tail[..22], &tail[..40], &tail[..3]),
        format!("GOCSPX-{}", &tail[..28]),
        format!("{slack}T00000000/B00000000/{}", &tail[..24]),
    ]
}

#[test]
fn keys_of_payment_and_other_services_are_hidden() {
    let mut cases = Vec::new();
    for key in payment_and_service_keys() {
        let secret = match key.split_once("/services/") {
            Some((_, path)) => path.to_string(),
            None => key.clone(),
        };
        cases.push((format!("use {key} now"), secret.clone()));
        cases.push((format!("คีย์{key}"), secret));
    }
    let tail = "a1B2c3D4".repeat(5);
    let header = "abcdefghijkl".to_string();
    cases.push((format!("Authorization: Bearer {header}"), header.clone()));
    cases.push((
        format!("-H \"authorization: bearer {header}\" x"),
        header.clone(),
    ));
    for name in [
        "key",
        "token",
        "secret",
        "password",
        "sig",
        "access_token",
        "api_key",
        "KEY",
    ] {
        for value in [&tail[..8], &tail[..]] {
            cases.push((
                format!("https://x.test/a?{name}={value}&page=2"),
                value.to_string(),
            ));
            cases.push((
                format!("https://x.test/a?page=2&{name}={value}#top"),
                value.to_string(),
            ));
        }
    }
    let mut kept = Vec::new();
    for (text, secret) in cases {
        let once = mask(&text).unwrap();
        if !once.contains("[masked") || once.contains(&secret) {
            kept.push(format!("{text} -> {once}"));
        }
        assert_eq!(mask(&once).unwrap(), once, "{text}");
    }
    assert!(kept.is_empty(), "{}", kept.join("\n"));
}

#[test]
fn a_hidden_url_value_leaves_the_rest_of_the_address() {
    let tail = "a1B2c3D4".repeat(3);
    for (text, masked) in [
        (
            format!("https://x.test/a?key={tail}&page=2"),
            "https://x.test/a?key=[masked a1B…]&page=2".to_string(),
        ),
        (
            "https://x.test/a?sig=Ab12Cd34%3D&id=7.".to_string(),
            "https://x.test/a?sig=[masked]&id=7.".to_string(),
        ),
        (
            "see https://x.test/a?token=Ab12Cd34, then".to_string(),
            "see https://x.test/a?token=[masked], then".to_string(),
        ),
        (
            ["https://hooks.slack", ".com/services/T0/B0/", &tail].concat(),
            ["https://hooks.slack", ".com/services/[masked]"].concat(),
        ),
    ] {
        assert_eq!(mask(&text).unwrap(), masked, "{text}");
    }
}

#[test]
fn hashes_ids_paths_thai_and_plain_addresses_are_left_alone() {
    for text in [
        "sha256 9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08",
        "md5 d41d8cd98f00b204e9800998ecf8427e  sha1 da39a3ee5e6b4b0d3255bfef95601890afd80709",
        "git 3f786850e387550fdab836ed7e6dc881de23001b and 3f78685..a1b2c3d",
        "550e8400-e29b-41d4-a716-446655440000",
        "C:\\Users\\somebody\\AppData\\Local\\Temp\\wt-tune\\target\\debug\\deps\\cotx-4f2a9c1b7d3e8a10.exe",
        "/srv/releases/2026-12-31T101500Z/node_modules/.cache/a1B2c3D4a1B2c3D4/main.js",
        "ร้านเปิดทุกวัน ลูกค้าแจ้งว่าเมนูหน้าแรกกดไม่ได้ตั้งแต่วันที่ 3 ธันวาคม",
        "https://x.test/a?id=550e8400-e29b-41d4-a716-446655440000&page=2",
        "https://x.test/a?id=a1B2c3D4a1B2c3D4a1B2&page=a1B2c3D4",
        "https://x.test/a?monkey=a1B2c3D4a1&design=a1B2c3D4a1",
        "https://x.test/a?key=user-profile-settings-page",
        "https://x.test/a?key=page-title-2026&sort=key",
        "https://x.test/a?sig=&key=12345678&password=null",
        "https://hooks.slack.com/services and https://api.slack.com/messaging/webhooks",
        "set npm_config_cache and npm_package_version, publish with pypi-publish-action-release",
        "keys that start with sk_live_ or sk_test_ or whsec_ or glpat- or GOCSPX- are secret",
        "risk_test_a1B2c3D4a1B2c3D4a1B2 and task_live_dashboard",
        "sk_test_configuration_of_the_shop",
        "SG.Orchard.Road and SG.config.ts",
        "Authorization: Bearer <token> or Authorization: Bearer $TOKEN",
    ] {
        assert_eq!(mask(text).unwrap(), text);
    }
}
