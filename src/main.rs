use std::{collections::HashMap, env};

pub trait Handler {
    fn call(self);
}

impl<F> Handler for F
where
    F: Fn(),
{
    fn call(self) {
        (self)();
    }
}


fn run<H>(handler: H) where H: Handler {
    handler.call();
}

macro_rules! register_routes {
    ($([$($seg:literal),*] => $function:ident),* $(,)?) => {
        fn route_and_dispatch(path: &[&str]) -> bool {
            $(
                {
                    let expected_route = [$($seg),*];
                    
                    if path.len() == expected_route.len() {
                        let mut matched = true;
                        let mut captured_args = HashMap::new();
                        
                        for (i, &actual_segment) in path.iter().enumerate() {
                            let expected_pattern = expected_route[i];
                            
                            if expected_pattern.starts_with(':') {
                                captured_args.insert(expected_pattern.to_string(), actual_segment.to_string());
                            } else if expected_pattern != actual_segment {
                                matched = false;
                                break;
                            }
                        }
                        
                        if matched {
                            run($function);
                            return true;
                        }
                    }
                }
            )*
            false
        }
    };
}

fn test_path() {
    println!("Test path");
}


register_routes! {
    ["test"] => test_path,
}

fn main() {
    println!("CLI Tool");
    let argv: Vec<String> = env::args().collect();
    println!("{argv:?}");

    let path: Vec<&str> = argv[1..]
        .iter()
        .map(|s| s.as_ref())
        .collect();
    let path = path.as_slice();
    println!("{path:?}");

    if !route_and_dispatch(&path) {
        println!("Route not found");
    }

}
