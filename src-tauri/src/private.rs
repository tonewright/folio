// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Takes out of a text what a person would not want to hand on with it.

/// The number of hexadecimal digits from which a word may be a key.
const KEY: usize = 64;
/// The most characters of a text that are kept.
const LENGTH: usize = 2_000;

/// Returns `text` on one line, with the folder of an account as `%USERPROFILE%` or `~` and anything like a key as `[key]`.
pub fn private(text: &str) -> String {
    let line: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    // Cut last, as half a key is no longer told from other digits.
    without_keys(&without_linux_home(&without_home(&line))).chars().take(LENGTH).collect()
}

/// The folders on Linux that hold one for each account, with what stands for them and the name. Wine has the last in each game's.
const LINUX: [(&str, &str); 5] = [
    ("/var/home/", "~"),
    ("/home/", "~"),
    ("/run/media/", "/run/media/~"),
    ("/media/", "/media/~"),
    (WINE, "/drive_c/users/~"),
];
const WINE: &str = "/drive_c/users/";

/// Takes out the names of accounts on Linux. Below another folder, one called `home` or `media` is a game's.
fn without_linux_home(text: &str) -> String {
    let (mut out, mut done) = (String::new(), 0);
    for (at, _) in text.match_indices('/') {
        let Some((folder, instead)) = LINUX.iter().find(|(folder, _)| text[at..].starts_with(folder)) else { continue };
        let before = &text[..at];
        let below =
            before.ends_with(|c: char| c.is_alphanumeric() || "/._-~)]".contains(c)) && !before.ends_with("://");
        if at < done || (below && *folder != WINE) {
            continue;
        }
        out = out + &text[done..at] + instead;
        let name = at + folder.len();
        done = text[name..].find(|c| " /\"':,".contains(c)).map_or(text.len(), |end| name + end);
    }
    out + &text[done..]
}

fn is_slash(c: char) -> bool {
    c == '\\' || c == '/'
}

/// Finds the folder by its form, with either slash and also with two, as the name of another account is no less private.
fn without_home(text: &str) -> String {
    const USERS: &str = "users";
    // In ASCII a letter keeps its place in lower case.
    let lower = text.to_ascii_lowercase();
    let (mut out, mut done) = (String::new(), 0);
    for (at, _) in lower.match_indices(USERS).filter(|(at, _)| text[..*at].ends_with(is_slash)) {
        let after = &text[at + USERS.len()..];
        let name = after.trim_start_matches(is_slash);
        let Some(root) = root(&text[..at]).filter(|root| *root >= done && name.len() < after.len()) else { continue };
        out += &text[done..root];
        out += "%USERPROFILE%";
        done = text.len() - name.len() + name.find(|c| is_slash(c) || "\"<>|:*?".contains(c)).unwrap_or(name.len());
    }
    out + &text[done..]
}

/// Returns where the drive starts, or the `\\server` or `\\server\share`, that `text` ends with.
fn root(text: &str) -> Option<usize> {
    let mut rest = text.trim_end_matches(is_slash);
    if rest.strip_suffix(':').is_some_and(|drive| drive.ends_with(|c: char| c.is_ascii_alphabetic())) {
        return Some(rest.len() - 2);
    }
    for _ in 0..2 {
        let before = rest.trim_end_matches(|c| !is_slash(c));
        rest = before.trim_end_matches(is_slash);
        // Two slashes within a path part its folders, as those of a text in quotes do.
        if before.len() - rest.len() >= 2 && !rest.ends_with(|c: char| c.is_alphanumeric() || c == ':') {
            return Some(rest.len());
        }
    }
    None
}

fn without_keys(text: &str) -> String {
    let ends = |c: char| !c.is_ascii_hexdigit();
    let word = |piece: &str| match piece.trim_end_matches(ends) {
        digits if digits.len() >= KEY => format!("[key]{}", &piece[digits.len()..]),
        _ => piece.to_owned(),
    };
    text.split_inclusive(ends).map(word).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_loses_the_name_of_an_account_and_every_key() {
        let key = "0A".repeat(32);
        for (text, left) in [
            (r"C:\Users\Some One\Games\a.pak: gone".to_owned(), r"%USERPROFILE%\Games\a.pak: gone"),
            (r#"at "d:\\users\\someone\\x" and c:/Users/someone"#.into(), r#"at "%USERPROFILE%\\x" and %USERPROFILE%"#),
            (r"D:\Games\Users\a and Users\b".into(), r"D:\Games\Users\a and Users\b"),
            (r"D:\\Games\\Users\\a".into(), r"D:\\Games\\Users\\a"),
            (r"C:\Users\O'Brien\a and C:\Users\bob:\users\x".into(), r"%USERPROFILE%\a and %USERPROFILE%:\users\x"),
            (r"at \\pc\c$\Users\bob\a and \\pc\Users\bob".into(), r"at %USERPROFILE%\a and %USERPROFILE%"),
            ("at /home/someone/a.pak: /var/home/b and \"/home/c\"".into(), "at ~/a.pak: ~ and \"~\""),
            ("/home/a, /home/b/x\n/home/c\n/home/d file:///home/e/x".into(), "~, ~/x ~ ~ file://~/x"),
            ("/run/media/someone/Disk/a.pak /media/b/Disk".into(), "/run/media/~/Disk/a.pak /media/~/Disk"),
            ("/home/a/.wine/drive_c/users/b/x".into(), "~/.wine/drive_c/users/~/x"),
            ("Game/home/x and ./media/y and /mnt/home/z".into(), "Game/home/x and ./media/y and /mnt/home/z"),
            (format!("0x{key}, {key}\r\nend"), "0x[key], [key]  end"),
            (format!("{}.bundle", &key[..32]), &format!("{}.bundle", &key[..32])),
        ] {
            assert_eq!(private(&text), left);
        }
        assert!(!private(&format!("{}{key}", " ".repeat(LENGTH - KEY / 2))).contains("0A"));
    }
}
