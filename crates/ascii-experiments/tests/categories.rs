//! The website's menu goes through the categories, so an experiment outside
//! them could not be reached.

use ascii_core::Category;
use ascii_experiments::{REGISTRY, in_category};

#[test]
fn every_experiment_is_in_the_menu_exactly_once() {
    let mut listed: Vec<&str> = Category::ALL.into_iter().flat_map(in_category).map(|r| r.meta.id).collect();
    let mut all: Vec<&str> = REGISTRY.iter().map(|r| r.meta.id).collect();
    listed.sort_unstable();
    all.sort_unstable();
    assert_eq!(listed, all);
}
