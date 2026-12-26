// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

use super::*;
use crate::kind::Kind;
use urtext_unreal::files::Keep;

/// Returns the listing of an archive that holds `paths`.
fn listing(paths: &[&str]) -> Listing {
    let listing = Listing::default();
    for path in paths {
        let (folder, name) = path.split_at(path.rfind('/').map_or(0, |at| at + 1));
        assert!(listing.folder(folder).unwrap()(name));
    }
    listing
}

fn catalogue() -> Catalogue {
    let base = listing(&[
        "Game/Art/T_B.uasset",
        "Game/Art/T_B.uexp",
        "Game/Art/T_A.uasset",
        "Game/Art/T_A.ubulk",
        "Game/Art/Old/T_Gone.uasset",
        "Game/Art.ini",
        "Game/Maps/Élan.umap",
        "Engine/Base.ini",
    ]);
    let patch = listing(&["game/art/t_b.UASSET", "Game/Art/T_A.ubulk", "Game/New/T_C.uasset"]);
    Catalogue::new(vec![base, patch], |path| !path.contains("Gone"))
}

fn found(catalogue: &Catalogue, archive: Option<usize>, folder: &str, text: &str) -> Vec<String> {
    let query = Query { archive, folder: folder.into(), text: text.into(), kind: None };
    catalogue.page(&catalogue.find(&query, |_| unreachable!()), 0, 80).paths
}

#[test]
fn the_files_of_a_folder_come_before_those_of_its_folders_and_the_parts_of_a_package_are_left_out() {
    let catalogue = catalogue();
    let art = ["Game/Art/T_A.uasset", "Game/Art/t_b.UASSET"];
    assert_eq!(found(&catalogue, None, "Game/Art/", ""), art);
    assert_eq!(found(&catalogue, None, "game/", "").first().unwrap(), "Game/Art.ini");
    assert_eq!((catalogue.len(), catalogue.packages()), (6, 4));
}

#[test]
fn an_archive_lists_what_it_holds_whether_or_not_the_game_sees_it() {
    let catalogue = catalogue();
    assert_eq!(found(&catalogue, Some(0), "Game/Art/Old/", ""), ["Game/Art/Old/T_Gone.uasset"]);
    assert_eq!(found(&catalogue, None, "Game/Art/Old/", "").len(), 0);
    // A part of a package that another archive holds stands alone here, and not in the game.
    let patch = ["Game/Art/T_A.ubulk", "Game/Art/t_b.UASSET", "Game/New/T_C.uasset"];
    assert_eq!(found(&catalogue, Some(1), "", ""), patch);
    assert_eq!(found(&catalogue, Some(9), "", "").len(), 0);
}

#[test]
fn a_file_is_found_by_its_path_in_any_case_with_every_archive_that_holds_it() {
    let catalogue = catalogue();
    let held = |path| catalogue.row(path).map(|row| (catalogue.holders(row), catalogue.sees(row)));
    assert_eq!(held("GAME/Art/T_B.uasset"), Some((vec![0, 1], true)));
    assert_eq!(held("Game/Art/Old/T_Gone.uasset"), Some((vec![0], false)));
    assert_eq!([held("Game/Art/T_B"), held("Game/T_B.uasset"), held("")], [None, None, None]);
}

#[test]
fn a_folder_lists_those_inside_it_with_the_files_below_each() {
    let catalogue = catalogue();
    let inside = |archive, folder| {
        let folders = catalogue.subfolders(archive, folder).into_iter();
        folders.map(|held| (held.path, held.files, held.nested)).collect::<Vec<_>>()
    };
    let expected = |held: &[(&str, usize, bool)]| -> Vec<_> {
        held.iter().map(|&(path, files, nested)| (path.to_owned(), files, nested)).collect()
    };
    assert_eq!(inside(None, ""), expected(&[("Engine/", 1, false), ("Game/", 5, true)]));
    assert_eq!(
        inside(None, "Game/"),
        expected(&[("Game/Art/", 2, false), ("Game/Maps/", 1, false), ("Game/New/", 1, false)])
    );
    assert_eq!(inside(Some(0), "Game/Art/"), expected(&[("Game/Art/Old/", 1, false)]));
    assert_eq!(inside(Some(1), "Game/"), expected(&[("Game/Art/", 2, false), ("Game/New/", 1, false)]));
}

#[test]
fn a_path_matches_every_word_in_any_order_and_case_and_a_kept_result_never_changes_an_answer() {
    let queries =
        [("", 6), ("t", 4), ("t_", 3), ("T_ aRt", 2), (r"Art\T_", 2), ("élan", 1), ("t_b", 1), ("t_", 3), ("t_ zz", 0)];
    let kept = catalogue();
    for (text, count) in queries {
        assert_eq!(found(&kept, None, "", text), found(&catalogue(), None, "", text), "{text}");
        assert_eq!(found(&kept, None, "", text).len(), count, "{text}");
    }
    assert_eq!(found(&kept, None, "Game/New/", "t_").len(), 1);
}

/// The interface answers the same cases in `test/paths.test.js`.
#[test]
fn a_package_and_a_match_are_what_the_interface_says_they_are() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../test/paths.json")).unwrap();
    for case in cases["packages"].as_array().unwrap() {
        assert_eq!(is_package(case[0].as_str().unwrap()), case[1], "{case}");
    }
    for case in cases["matches"].as_array().unwrap() {
        let [path, text] = [0, 1].map(|at| case[at].as_str().unwrap());
        let one = Catalogue::new(vec![listing(&[path])], |_| true);
        assert_eq!(found(&one, None, "", text).len() == 1, case[2], "{case}");
    }
}

#[test]
fn a_kind_narrows_what_the_words_leave() {
    let catalogue = catalogue();
    let query = Query { text: "ini".into(), kind: Some(Kind::Text), ..Query::default() };
    let rows = catalogue.find(&query, |rows| vec![Kind::Other, Kind::Text].into_iter().take(rows.len()).collect());
    assert_eq!(catalogue.page(&rows, 0, 80).paths, ["Game/Art.ini"]);
    assert_eq!(catalogue.page(&rows, 1, 80).paths.len(), 0);
}

#[test]
fn a_file_has_a_place_among_those_found_only_if_it_is_one_of_them() {
    let catalogue = catalogue();
    let rows = catalogue.find(&Query { text: "t_".into(), ..Query::default() }, |_| unreachable!());
    let last = catalogue.page(&rows, rows.len() - 1, 1).paths[0].to_uppercase();
    assert_eq!(catalogue.place(&rows, &last), Some(rows.len() - 1));
    assert_eq!([catalogue.place(&rows, "Game/Art.ini"), catalogue.place(&rows, "none")], [None, None]);
}
