use std::sync::LazyLock;

use regex::{Captures, Regex};

use crate::{Result, refuse};

const HIDDEN: &str = "[masked]";

const SHAPES: &str = concat!(
    r"(?s)-----BEGIN [A-Z ]*PRIVATE KEY[A-Z ]*-----.*?(?:-----END [A-Z ]*PRIVATE KEY[A-Z ]*-----|\z)",
    r"|(?-u:\b)(?:sk-ant-[A-Za-z0-9_-]{8,}|sk-[A-Za-z0-9_-]{16,}|gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}",
    r"|AKIA[0-9A-Z]{16}|xox[abposr]-[A-Za-z0-9-]{10,}|AIza[A-Za-z0-9_-]{30,}",
    r"|(?:sk|rk)_(?:live|test)_[A-Za-z0-9]{16,}|whsec_[A-Za-z0-9+/=]{24,}",
    r"|glpat-[A-Za-z0-9_-]{20,}|npm_[A-Za-z0-9]{30,}|pypi-AgE[A-Za-z0-9_-]{20,}",
    r"|SG\.[A-Za-z0-9_-]{16,}\.[A-Za-z0-9_-]{30,}|GOCSPX-[A-Za-z0-9_-]{20,}",
    r"|eyJ[A-Za-z0-9_-]{4,}\.[A-Za-z0-9_-]{4,}\.[A-Za-z0-9_-]*)",
);
const BEARER: &str = r"(?i)((?-u:\b)bearer\s+)([A-Za-z0-9._~+/=-]{8,})";
const BEARER_HEADER: &str =
    r#"(?i)(authorization["']?[ \t]*[:=][ \t]*["']?bearer[ \t]+)[A-Za-z0-9._~+/=-]{8,}"#;
const WEBHOOK: &str =
    r"(hooks\.slack(?:-gov)?\.com/(?:services|workflows|triggers)/)[A-Za-z0-9_+/-]{8,}";
const QUERY: &str = concat!(
    r#"(?i)([?&](?:amp;)?(key|api[_-]?key|sig|signature|password|secret|client_secret"#,
    r#"|token|access_token|refresh_token)=)"#,
    r#"([[:ascii:]&&[^\s"'<>()\[\]&#]]*[[:ascii:]&&[^\s"'<>()\[\]&#.,;:]])"#,
);
const IN_URL: &str = r"(://[^\s/:@]*:)([^\s/@]+)@";
const LABELLED: &str = concat!(
    r#"(?i)((password|passwd|token|secret|api[ _-]?key|รหัสผ่าน)[A-Za-z0-9_\p{Thai}]*["']?[ \t]*[:=][ \t]*)"#,
    r#"(?:"([^"\n]+)"|'([^'\n]+)'|["']?([[:ascii:]&&[^\s"']]*[[:ascii:]&&[^\s"',;&]]))"#,
);

static PATTERNS: LazyLock<std::result::Result<[Regex; 7], regex::Error>> = LazyLock::new(|| {
    Ok([
        Regex::new(SHAPES)?,
        Regex::new(BEARER)?,
        Regex::new(BEARER_HEADER)?,
        Regex::new(WEBHOOK)?,
        Regex::new(QUERY)?,
        Regex::new(IN_URL)?,
        Regex::new(LABELLED)?,
    ])
});

pub fn mask(text: &str) -> Result<String> {
    let [shapes, bearer, header, webhook, query, in_url, labelled] = match &*PATTERNS {
        Ok(patterns) => patterns,
        Err(cause) => return refuse(format!("cannot mask keys, nothing written: {cause}")),
    };
    let hinted = |value: &str| match value.char_indices().nth(19) {
        Some(_) if !value.starts_with('-') => {
            format!("[masked {}…]", value.chars().take(3).collect::<String>())
        }
        _ => HIDDEN.to_string(),
    };
    let text = shapes.replace_all(text, |found: &Captures| hinted(&found[0]));
    let text = bearer.replace_all(&text, |found: &Captures| {
        let value = &found[2];
        if value.len() >= 20 || value.contains(|letter: char| letter.is_ascii_digit()) {
            format!("{}{}", &found[1], hinted(value))
        } else {
            found[0].to_string()
        }
    });
    let kept = format!("${{1}}{HIDDEN}");
    let text = header.replace_all(&text, &kept);
    let text = webhook.replace_all(&text, &kept);
    let text = query.replace_all(&text, in_query);
    let text = in_url.replace_all(&text, format!("${{1}}{HIDDEN}@"));
    let text = labelled.replace_all(&text, after_label);
    Ok(text.into_owned())
}

fn in_query(found: &Captures) -> String {
    let (name, value) = (found[2].to_lowercase(), &found[3]);
    let password = name == "password";
    let slug = (name.ends_with("key") || name.starts_with("sig"))
        && value.split(['-', '_', '.']).all(|part| {
            part.chars().all(|letter| letter.is_ascii_alphabetic())
                || part.chars().all(|letter| letter.is_ascii_digit())
        });
    if slug || !looks_secret(value, password) {
        return found[0].to_string();
    }
    format!("{}{}", &found[1], masked(value, password))
}

fn masked(value: &str, password: bool) -> String {
    match value {
        long if !password && long.len() >= 20 => format!("[masked {}…]", &long[..3]),
        _ => HIDDEN.to_string(),
    }
}

fn after_label(found: &Captures) -> String {
    let whole = &found[0];
    let Some(value) = found.get(3).or(found.get(4)).or(found.get(5)) else {
        return whole.to_string();
    };
    let label = found[2].to_lowercase();
    let password = label.starts_with("pass") || label == "รหัสผ่าน";
    if !looks_secret(value.as_str(), password) {
        return whole.to_string();
    }
    let start = value.start() - found.get_match().start();
    let end = value.end() - found.get_match().start();
    let hidden = masked(value.as_str(), password);
    format!("{}{hidden}{}", &whole[..start], &whole[end..])
}

fn looks_secret(value: &str, password: bool) -> bool {
    if !value.is_ascii() || value.starts_with("[masked") {
        return false;
    }
    if password {
        return value.len() >= 4
            && !["null", "none", "true", "false", "undefined"]
                .iter()
                .any(|word| value.eq_ignore_ascii_case(word));
    }
    let mixed = value.contains(|letter: char| letter.is_ascii_alphabetic())
        && value.contains(|letter: char| letter.is_ascii_digit());
    !value.contains(char::is_whitespace) && (value.len() >= 20 || (mixed && value.len() >= 8))
}
