use super::*;
use rune_dbus::{EncodeBody, Message, MessageFlags};

#[test]
fn open_uri_call_body_encodes_and_decodes_openuri_intent() {
    let uri = "https://example.com/path?query=1";
    let body = open_uri_call_body(uri);
    assert_eq!(
        <(&str, VarDict, VarDict) as EncodeBody>::body_signature().as_str(),
        "sa{sv}a{sv}"
    );

    let msg = Message::method_call(
        1,
        Some(DESTINATION),
        OBJECT_PATH,
        Some(INTERFACE),
        INVOKE_INTENT,
        MessageFlags::NONE,
        &body,
    )
    .expect("OpenURI method call encodes");
    assert_eq!(msg.header.destination.as_deref(), Some(DESTINATION));
    assert_eq!(msg.header.interface.as_deref(), Some(INTERFACE));
    assert_eq!(msg.header.member.as_deref(), Some(INVOKE_INTENT));

    let (intent, hints, request): (String, VarDict, VarDict) =
        msg.decode_body().expect("OpenURI call body decodes");
    assert_eq!(intent, "OpenURI");
    assert!(hints.is_empty());
    assert_eq!(request.len(), 1);
    assert_eq!(
        request.get("uri"),
        Some(&Value::Str(uri.to_owned()))
    );
}

#[cfg(feature = "desktop-shell")]
mod path_uri_tests {
    use std::path::Path;

    use rune_el::open_path::PathAction;

    use crate::open_path::freedesktop::aurora_uri;

    const CYRILLIC_FILE_URI: &str = "file:///tmp/%D0%94%D0%BE%D0%BA%D1%83%D0%BC%D0%B5%D0%BD%D1%82%D1%8B/%D0%BE%D1%82%D1%87%D1%91%D1%82%202026.txt";
    const CYRILLIC_DIRECTORY_URI: &str = "aurora-ru.omp.filemanager:openDirectory?/tmp/%D0%94%D0%BE%D0%BA%D1%83%D0%BC%D0%B5%D0%BD%D1%82%D1%8B/%D0%BE%D1%82%D1%87%D1%91%D1%82%202026";
    const CYRILLIC_PARENT_DIRECTORY_URI: &str = "aurora-ru.omp.filemanager:openDirectory?/tmp/%D0%94%D0%BE%D0%BA%D1%83%D0%BC%D0%B5%D0%BD%D1%82%D1%8B";

    #[test]
    fn open_file_with_spaces_and_cyrillic_is_percent_encoded() {
        let path = Path::new("/tmp/Документы/отчёт 2026.txt");
        assert_eq!(aurora_uri(path, PathAction::Open, false).as_deref(), Some(CYRILLIC_FILE_URI));
    }

    #[test]
    fn open_directory_uses_filemanager_open_directory_uri() {
        let path = Path::new("/tmp/Документы/отчёт 2026");
        assert_eq!(
            aurora_uri(path, PathAction::Open, true).as_deref(),
            Some(CYRILLIC_DIRECTORY_URI)
        );
    }

    #[test]
    fn reveal_file_uses_parent_directory_through_filemanager() {
        let path = Path::new("/tmp/Документы/отчёт 2026.txt");
        assert_eq!(
            aurora_uri(path, PathAction::Reveal, false).as_deref(),
            Some(CYRILLIC_PARENT_DIRECTORY_URI)
        );
    }

    #[test]
    fn reveal_directory_uses_filemanager_open_directory_uri() {
        let path = Path::new("/tmp/Документы/отчёт 2026");
        assert_eq!(
            aurora_uri(path, PathAction::Reveal, true).as_deref(),
            Some(CYRILLIC_DIRECTORY_URI)
        );
    }

    #[test]
    fn directory_uri_rejects_relative_path_and_nul() {
        let relative = Path::new("Документы");
        assert_eq!(aurora_uri(relative, PathAction::Open, true), None);
        assert_eq!(aurora_uri(relative, PathAction::Reveal, true), None);

        use std::os::unix::ffi::OsStrExt;
        let with_nul = Path::new(std::ffi::OsStr::from_bytes(b"/tmp/bad\0dir"));
        assert_eq!(aurora_uri(with_nul, PathAction::Open, true), None);
        assert_eq!(aurora_uri(with_nul, PathAction::Reveal, true), None);
    }
}
