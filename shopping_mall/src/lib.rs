mod mall;

pub use mall::*;

use std::collections::HashMap;

pub fn biggest_store(mall: &Mall) -> (String, Store) {
    let mut name = String::new();
    let mut store: Option<Store> = None;

    for floor in mall.floors.values() {
        for (n, s) in &floor.stores {
            if store.is_none()
                || s.square_meters > store.as_ref().unwrap().square_meters
            {
                name = n.clone();
                store = Some(s.clone());
            }
        }
    }

    (name, store.unwrap())
}

pub fn highest_paid_employee(mall: &Mall) -> Vec<(String, Employee)> {
    let mut max_salary = 0.0;

    for floor in mall.floors.values() {
        for store in floor.stores.values() {
            for employee in store.employees.values() {
                if employee.salary > max_salary {
                    max_salary = employee.salary;
                }
            }
        }
    }

    let mut result = Vec::new();

    for floor in mall.floors.values() {
        for store in floor.stores.values() {
            for (name, employee) in &store.employees {
                if employee.salary == max_salary {
                    result.push((name.clone(), *employee));
                }
            }
        }
    }

    result
}

pub fn nbr_of_employees(mall: &Mall) -> usize {
    let mut count = mall.guards.len();

    for floor in mall.floors.values() {
        for store in floor.stores.values() {
            count += store.employees.len();
        }
    }

    count
}

pub fn check_for_securities(
    mall: &mut Mall,
    guards: HashMap<String, Guard>,
) {
    let mut total_size = 0;

    for floor in mall.floors.values() {
        for store in floor.stores.values() {
            total_size += store.square_meters;
        }
    }

    let needed = ((total_size as f64) / 200.0).ceil() as usize;

    if mall.guards.len() < needed {
        let mut missing = needed - mall.guards.len();

        for (name, guard) in guards {
            if missing == 0 {
                break;
            }

            mall.guards.insert(name, guard);
            missing -= 1;
        }
    }
}

pub fn cut_or_raise(mall: &mut Mall) {
    for floor in mall.floors.values_mut() {
        for store in floor.stores.values_mut() {
            for employee in store.employees.values_mut() {
                let hours =
                    employee.working_hours.1 - employee.working_hours.0;

                if hours >= 10 {
                    employee.salary *= 1.1;
                } else {
                    employee.salary *= 0.9;
                }
            }
        }
    }
}