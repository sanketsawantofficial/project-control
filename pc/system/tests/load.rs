//! How busy the whole PC is (Stats): the processor and graphics card figures worked out
//! from Windows' counters, on any computer.

use deck_system::load::{cpu_percent, gpu_percent};

#[test]
fn the_processor_is_busy_for_the_time_it_was_not_idle() {
    // Kernel time counts idle time too: 100 ticks in all, 75 idle, so 25% busy
    assert_eq!(cpu_percent((0, 0, 0), (75, 80, 20)), Some(25.0));
    assert_eq!(
        cpu_percent((10, 10, 10), (10, 10, 10)),
        None,
        "no time passed"
    );
    assert_eq!(
        cpu_percent((50, 0, 0), (40, 10, 0)),
        None,
        "a clock that went back"
    );
}

#[test]
fn the_graphics_card_is_its_busiest_engine_over_every_program() {
    let items = vec![
        (
            "pid_10_luid_0x0_0xD1F5_phys_0_eng_0_engtype_3D".to_string(),
            30.0,
        ),
        (
            "pid_22_luid_0x0_0xD1F5_phys_0_eng_0_engtype_3D".to_string(),
            25.0,
        ),
        (
            "pid_10_luid_0x0_0xD1F5_phys_0_eng_3_engtype_VideoEncode".to_string(),
            40.0,
        ),
    ];
    assert_eq!(gpu_percent(&items), Some(55.0));
    assert_eq!(gpu_percent(&[]), None);
    let flooded = vec![
        ("pid_1_luid_a_eng_0".to_string(), 80.0),
        ("pid_2_luid_a_eng_0".to_string(), 70.0),
    ];
    assert_eq!(gpu_percent(&flooded), Some(100.0));
}
