use std::collections::HashMap;



pub struct CmdContext<S = ()> {
    pub args: HashMap<String, String>,
    pub flags: HashMap<String, Option<String>>,
    pub state: S,
}

pub trait FromContext<S>: Sized {
    fn extract(ctx: &CmdContext<S>) -> Self;
}

pub trait Handler<Args, S> {
    fn call(self, ctx: &CmdContext<S>);
}

macro_rules! impl_handler {
    ($($ty:ident),*) => {
        impl<Func, S, $($ty),*> Handler<($($ty,)*), S> for Func
        where
            Func: Fn($($ty),*),
            $($ty: FromContext<S>),*
        {
            fn call(self, ctx: &CmdContext<S>) {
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

pub fn run<Args, S, H>(handler: H, ctx: &CmdContext<S>) 
    where 
        H: Handler<Args, S>
{
    handler.call(ctx);
}

#[macro_export]
macro_rules! register_routes {
    ($ctx_ty:ty => {$([$($seg:literal),*] => $function:ident),* $(,)?}) => {
        fn route_and_dispatch(path: &[&str], ctx: &mut CmdContext<$ctx_ty>) -> bool {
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



#[macro_export]
macro_rules! define_args {
    ($(
        $(#[$meta:meta])*
        $vis:vis $name:ident $(: $ty:ty)? => $key:expr $(, $parse:expr)?;
    )+) => {
        $(
            define_args!(@one $(#[$meta])* $vis $name $(: $ty)? => $key $(, $parse)?);
        )+
    };

    (@one $(#[$meta:meta])* $vis:vis $name:ident => $key:expr) => {
        $(#[$meta])*
        $vis struct $name(pub String);

        impl<C> FromContext<C> for $name {
            fn extract(ctx: &CmdContext<C>) -> Self {
                Self(ctx.args.get($key).cloned().unwrap_or_default())
            }
        }
    };

    (@one $(#[$meta:meta])* $vis:vis $name:ident : $ty:ty => $key:expr) => {
        $(#[$meta])*
        $vis struct $name(pub $ty);

        impl<C> FromContext<C> for $name {
            fn extract(ctx: &CmdContext<C>) -> Self {
                Self(
                    ctx.args
                    .get($key)
                    .and_then(|s| s.parse::<$ty>().ok())
                    .unwrap_or_default(),
                )
            }
        }
    };

    (@one $(#[$meta:meta])* $vis:vis $name:ident : $ty:ty => $key:expr, $parse:expr) => {
        $(#[$meta])*
        $vis struct $name(pub $ty);

        impl<C> FromContext<C> for $name {
            fn extract(ctx: &CmdContext<C>) -> Self {
                Self(
                    ctx.args
                    .get($key)
                    .map(|s| ($parse)(s.as_str()))
                    .unwrap_or_default(),
                )
            }
        }
    };


    (@one $(#[$meta:meta])* $vis:vis $name:ident => $key:expr, $parse:expr) => {
        $(#[$meta])*
        $vis struct $name(pub String);

        impl<C> FromContext<C> for $name {
            fn extract(ctx: &CmdContext<C>) -> Self {
                Self(
                    ctx.args
                    .get($key)
                    .map(|s| ($parse)(s.as_str()))
                    .unwrap_or_default(),
                )
            }
        }
    };
}



