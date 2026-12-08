extern crate std;

use super::dummy_register_data;
use super::support::{sim, Sim};
use crate::TokenError;
use soroban_sdk::{testutils::Address as _, testutils::Events as _, Address, Env, Vec};

const OLD_LIMIT: u32 = 128;
const MANY: u32 = 5_000;

fn token_events(s: &Sim) -> usize {
    s.e.events().all().filter_by_contract(&s.token.address).events().len()
}

fn footprint<T>(e: &Env, f: impl FnOnce() -> T) -> (u32, u32, u32, u32, u32) {
    f();
    let r = e.cost_estimate().resources();
    (r.disk_read_entries, r.memory_read_entries, r.write_entries, r.disk_read_bytes, r.write_bytes)
}

fn records(s: &Sim) -> usize {
    s.e.to_ledger_snapshot()
        .ledger_entries
        .iter()
        .filter(|(key, _)| std::format!("{key:?}").contains("StringM(Admitted)"))
        .count()
}

fn plant_legacy(s: &Sim, accounts: &[Address]) {
    s.e.as_contract(&s.token.address, || {
        let mut state = crate::pilot::policy(&s.e);
        for a in accounts {
            state.admitted.push_back(a.clone());
        }
        crate::pilot::store(&s.e, &state);
    });
}

#[test]
fn each_account_gets_exactly_one_record_and_repeats_change_nothing() {
    let s = sim(3, true);
    let a = Address::generate(&s.e);
    let before = records(&s);
    s.token.set_admitted(&a, &true, &s.registrar);
    assert_eq!(token_events(&s), 1);
    s.token.set_admitted(&a, &true, &s.registrar);
    assert_eq!(token_events(&s), 0);
    assert_eq!(records(&s), before + 1);
    assert!(s.token.is_admitted(&a));
    assert!(s.token.pilot_policy().admitted.is_empty());
    s.token.set_admitted(&a, &false, &s.registrar);
    assert_eq!(token_events(&s), 1);
    s.token.set_admitted(&a, &false, &s.registrar);
    assert_eq!(token_events(&s), 0);
    assert!(!s.token.is_admitted(&a));
    assert_eq!(records(&s), before);
}

#[test]
fn admitting_one_account_never_admits_another() {
    let s = sim(3, true);
    let a = Address::generate(&s.e);
    let b = Address::generate(&s.e);
    s.token.set_admitted(&a, &true, &s.registrar);
    assert!(s.token.is_admitted(&a));
    assert!(!s.token.is_admitted(&b));
    s.token.set_admitted(&b, &true, &s.registrar);
    s.token.set_admitted(&a, &false, &s.registrar);
    assert!(!s.token.is_admitted(&a));
    assert!(s.token.is_admitted(&b));
}

#[test]
fn only_the_registrar_can_admit_or_migrate() {
    let s = sim(3, true);
    let outsider = Address::generate(&s.e);
    let a = Address::generate(&s.e);
    assert_eq!(s.token.try_set_admitted(&a, &true, &outsider).err().unwrap().unwrap(), TokenError::NotRegistrar.into());
    assert_eq!(s.token.try_migrate_admissions(&10, &outsider).err().unwrap().unwrap(), TokenError::NotRegistrar.into());
    assert!(!s.token.is_admitted(&a));
}

#[test]
fn revoking_admission_stops_the_account_from_moving_money() {
    let s = sim(3, true);
    let first = s.user(1);
    s.mint.mint(&first, &1_000);
    s.token.set_admitted(&first, &false, &s.registrar);
    let refused = s.token.try_deposit(&first, &first, &500);
    assert_eq!(refused.err().unwrap().unwrap(), TokenError::PilotNotAdmitted.into());
    s.token.set_admitted(&first, &true, &s.registrar);
    s.token.deposit(&first, &first, &500);
}

#[test]
fn the_registration_grant_admits_and_a_second_registration_is_refused() {
    let s = sim(3, true);
    let pending = Address::generate(&s.e);
    assert!(!s.token.is_admitted(&pending));
    let auditor_id = s.allow(&pending, 1, &s.registrar);
    assert!(s.token.is_admitted(&pending));
    s.token.register(&pending, &auditor_id, &dummy_register_data(&s.e));
    assert!(s.token.try_register(&pending, &auditor_id, &dummy_register_data(&s.e)).is_err());
}

#[test]
fn admits_far_more_than_the_old_list_with_an_unchanging_footprint() {
    let s = sim(3, true);
    s.e.cost_estimate().budget().reset_unlimited();
    let first = Address::generate(&s.e);
    let first_admit = footprint(&s.e, || s.token.set_admitted(&first, &true, &s.registrar));
    let first_check = footprint(&s.e, || s.token.is_admitted(&first));
    let mut all = Vec::new(&s.e);
    for _ in 0..MANY {
        let a = Address::generate(&s.e);
        s.token.set_admitted(&a, &true, &s.registrar);
        all.push_back(a);
    }
    assert!(MANY > OLD_LIMIT * 30);
    let last = Address::generate(&s.e);
    let last_admit = footprint(&s.e, || s.token.set_admitted(&last, &true, &s.registrar));
    let last_check = footprint(&s.e, || s.token.is_admitted(&first));
    std::println!("admit footprint {first_admit:?} -> {last_admit:?}; check {first_check:?} -> {last_check:?}");
    assert_eq!(first_admit, last_admit);
    assert_eq!(first_check, last_check);
    assert!(s.token.pilot_policy().admitted.is_empty());
    assert!(all.iter().all(|a| s.token.is_admitted(&a)));
}

#[test]
fn legacy_list_members_stay_admitted_and_migrate_in_resumable_batches() {
    let s = sim(3, true);
    let legacy: std::vec::Vec<Address> = (0..5).map(|_| Address::generate(&s.e)).collect();
    plant_legacy(&s, &legacy);
    assert!(legacy.iter().all(|a| s.token.is_admitted(a)));
    assert_eq!(s.token.migrate_admissions(&2, &s.registrar), 3);
    assert_eq!(s.token.migrate_admissions(&2, &s.registrar), 1);
    assert_eq!(s.token.migrate_admissions(&10, &s.registrar), 0);
    assert_eq!(s.token.migrate_admissions(&10, &s.registrar), 0);
    assert!(s.token.pilot_policy().admitted.is_empty());
    assert!(legacy.iter().all(|a| s.token.is_admitted(a)));
    assert_eq!(records(&s), 5);
}

#[test]
fn touching_a_legacy_member_moves_it_without_a_duplicate() {
    let s = sim(3, true);
    let a = Address::generate(&s.e);
    plant_legacy(&s, &[a.clone()]);
    s.token.set_admitted(&a, &true, &s.registrar);
    assert_eq!(token_events(&s), 0);
    assert!(s.token.pilot_policy().admitted.is_empty());
    assert_eq!(records(&s), 1);
    s.token.set_admitted(&a, &false, &s.registrar);
    assert!(!s.token.is_admitted(&a));
    assert_eq!(records(&s), 0);
}

#[test]
fn admitted_users_keep_transacting_after_the_old_limit() {
    let s = sim(3, true);
    s.e.cost_estimate().budget().reset_unlimited();
    for _ in 0..OLD_LIMIT + 2 {
        s.token.set_admitted(&Address::generate(&s.e), &true, &s.registrar);
    }
    let first = s.user(1);
    let second = s.user(1);
    s.mint.mint(&first, &1_000);
    s.token.deposit(&first, &first, &500);
    s.token.merge(&first);
    assert!(s.token.is_admitted(&first) && s.token.is_admitted(&second));
}
