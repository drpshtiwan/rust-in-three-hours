use basics::{data, errors, ownership, syntax, traits};

fn main() {
    println!("== chapter 3");
    for (name, section) in [
        ("variables", syntax::variables as fn()),
        ("numbers", syntax::numbers),
        ("functions", syntax::functions),
        ("control flow", syntax::control_flow),
        ("strings", syntax::strings),
        ("tuples and arrays", syntax::tuples_and_arrays),
        ("vectors", syntax::vectors),
        ("maps", syntax::maps),
        ("closures", syntax::closures),
        ("iterators", syntax::iterators),
    ] {
        println!("-- {name}");
        section();
    }
    println!("== chapter 4");
    ownership::moves_and_borrows();
    ownership::three_fixes();
    ownership::borrow_in_loops();
    println!("== chapter 5");
    data::matches();
    data::options();
    data::events();
    println!("== chapter 6");
    errors::show();
    errors::show_files();
    println!("== chapter 7");
    traits::show();
}
