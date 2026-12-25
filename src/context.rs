use std::collections::HashMap;

use crate::config::AppConfig;



pub struct CmdContext {
    pub args: HashMap<String, String>,
    pub flags: HashMap<String, Option<String>>,
    pub config: AppConfig,
}

pub trait FromContext: Sized {
    fn extract(ctx: &CmdContext) -> Self;
}

pub trait Handler<Args> {
    fn call(self, ctx: &CmdContext);
}

macro_rules! impl_handler {
    ($($ty:ident),*) => {
        impl<Func, $($ty),*> Handler<($($ty,)*)> for Func
        where
            Func: Fn($($ty),*),
            $($ty: FromContext),*
        {
            fn call(self, ctx: &CmdContext) {
                let _ = ctx;
                (self)($($ty::extract(ctx)),*);
            }
        }
    };
}

impl_handler!();
impl_handler!(A);
impl_handler!(A, B);
impl_handler!(A, B, C);
impl_handler!(A, B, C, D);
impl_handler!(A, B, C, D, E);
impl_handler!(A, B, C, D, E, F);
impl_handler!(A, B, C, D, E, F, G);
impl_handler!(A, B, C, D, E, F, G, H);

pub fn run<Args, H>(handler: H, ctx: &CmdContext) 
    where 
        H: Handler<Args>
{
    handler.call(ctx);
}

#[macro_export]
macro_rules! register_routes {
    ($([$($seg:literal),*] => $function:ident),* $(,)?) => {
        fn route_and_dispatch(path: &[&str], ctx: &mut CmdContext) -> bool {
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
                            ctx.args.extend(captured_args);
                            $crate::context::run($function, ctx);
                            return true;
                        }
                    }
                }
            )*
            false
        }
    };
}
