//! PG26 routing checks independent of the vendor pack checkout.

use silabs_data_gen::perimap::{compile, route};
use silabs_data_gen::pins::Family;

const CHIP: &str = "EFM32PG26B500F3200IM68";

#[test]
fn timer_blocks_follow_the_device_header_counter_widths() {
    let map = compile().unwrap();
    // TIMERn_CNTWIDTH in efm32pg26b500f3200im68.h. The SVD reports
    // version 1 for every timer, including the two wide timers at the end.
    for n in 0..10 {
        let name = format!("TIMER{n}_NS");
        let timer = route(&map, CHIP, &name, Some("1"), 2).unwrap();
        let block = match n {
            0 | 1 | 8 | 9 => "TIMER32",
            _ => "TIMER",
        };
        assert_eq!(timer.block, block, "{name}");
        assert_eq!(timer.version, "s2v1");
    }
}

#[test]
fn factory_data_uses_the_config_6_layout_and_user_page() {
    let map = compile().unwrap();
    let devinfo = route(&map, CHIP, "DEVINFO", Some("0.0"), 2).unwrap();
    assert_eq!(devinfo.version, "s2v0_mg26");
    let page = route(&map, CHIP, "USERDATA", None, 2).unwrap();
    assert_eq!(page.version, "s2v1");
}

#[test]
fn eusart_routes_respect_port_and_package_limits() {
    let pins = Family::parse(include_str!("../../data/pins/efm32pg26.yaml")).unwrap();
    // PC00 works in EM2 but lies outside the EUSART0 TX port mask.
    let pa00 = (0, 0);
    let pc00 = (2, 0);
    let bonded = [pa00, pc00].into_iter().collect();
    assert!(pins.em2.unwrap().contains(pc00));
    let tx = |name: &str| pins.peripherals[name]["TX"].filter(&bonded);
    assert_eq!(tx("EUSART0"), [(0, pa00)].into_iter().collect());
    assert_eq!(tx("EUSART1"), [(0, pa00), (0, pc00)].into_iter().collect());
}
