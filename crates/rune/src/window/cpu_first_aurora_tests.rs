use super::CpuFirst;

#[test]
fn aurora_os_release_parser_detects_id_line_variants() {
    assert!(super::aurora_os_release("NAME=\"Aurora\"\nID=auroraos\n"));
    assert!(super::aurora_os_release("ID=\"auroraos\"\n"));
    assert!(super::aurora_os_release("ID='auroraos'\n"));
    assert!(super::aurora_os_release("  ID = auroraos  \n"));
    assert!(!super::aurora_os_release("NAME=\"Ubuntu\"\nID=ubuntu\n"));
    assert!(!super::aurora_os_release("# ID=auroraos\nID=ubuntu\n"));
    assert!(!super::aurora_os_release("ID=auroraos-extra\n"));
    assert!(!super::aurora_os_release(""));
}

#[test]
fn aurora_defaults_auto_to_only_unless_env_is_set_or_host_is_not_aurora() {
    use CpuFirst::{Auto, Gpu, Off, Only};
    for (configured, env, aurora, expected) in [
        (Auto, None, true, Only),
        (Auto, None, false, Auto),
        (Auto, Some("auto"), true, Auto),
        (Auto, Some(""), true, Auto),
        (Auto, Some("only"), true, Only),
        (Auto, Some("gpu"), true, Gpu),
        (Auto, Some("0"), true, Off),
        (Auto, Some("bogus"), true, Auto),
        (Gpu, None, true, Gpu),
        (Only, None, true, Only),
        (Off, None, true, Off),
        (Gpu, Some("only"), false, Only),
        (Off, Some("gpu"), false, Gpu),
    ] {
        assert_eq!(
            configured.resolve_with_aurora(env, aurora),
            expected,
            "{configured:?} env={env:?} aurora={aurora}",
        );
    }
}

#[test]
fn resolve_effective_honors_env_overrides_regardless_of_host() {
    assert_eq!(CpuFirst::Auto.resolve_effective(Some("only")), CpuFirst::Only);
    assert_eq!(CpuFirst::Auto.resolve_effective(Some("gpu")), CpuFirst::Gpu);
    assert_eq!(CpuFirst::Auto.resolve_effective(Some("auto")), CpuFirst::Auto);
    assert_eq!(CpuFirst::Gpu.resolve_effective(None), CpuFirst::Gpu);
    assert_eq!(CpuFirst::Off.resolve_effective(None), CpuFirst::Off);
}

#[test]
fn aurora_missing_cpu_boot_warning_resolves_unset_auto_to_only() {
    use super::format_missing_cpu_boot_warning_with_aurora as format_with_aurora;

    // Aurora OS: unset Auto resolves to Only, so a cpu-boot-less build warns with a clear source;
    // any explicit env (even empty/auto/bogus) keeps the ordinary override rules.
    let msg = format_with_aurora(CpuFirst::Auto, "RUNE_CPU_FIRST", None, true)
        .expect("Aurora unset Auto must warn without cpu-boot");
    assert!(msg.contains("CpuFirst::Only") && msg.contains("Aurora") && msg.contains("cpu-boot"), "{msg}");
    for env in [Some(""), Some("bogus"), Some("auto")] {
        let expected = format_with_aurora(CpuFirst::Auto, "RUNE_CPU_FIRST", env, false);
        assert_eq!(format_with_aurora(CpuFirst::Auto, "RUNE_CPU_FIRST", env, true), expected, "env={env:?}");
    }
    assert_eq!(format_with_aurora(CpuFirst::Off, "RUNE_CPU_FIRST", None, true), None);
}
