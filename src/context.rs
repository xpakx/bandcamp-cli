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

impl<F> Handler<()> for F
where
    F: Fn(),
{
    fn call(self, _ctx: &CmdContext) {
        (self)();
    }
}

impl<F, A> Handler<(A,)> for F
where
    F: Fn(A),
    A: FromContext,
{
    fn call(self, ctx: &CmdContext) {
        (self)(A::extract(ctx));
    }
}

impl<F, A, B> Handler<(A, B)> for F
where
    F: Fn(A, B),
    A: FromContext,
    B: FromContext,
{
    fn call(self, ctx: &CmdContext) {
        (self)(A::extract(ctx), B::extract(ctx));
    }
}

impl<F, A, B, C> Handler<(A, B, C)> for F
where
    F: Fn(A, B, C),
    A: FromContext,
    B: FromContext,
    C: FromContext,
{
    fn call(self, ctx: &CmdContext) {
        (self)(A::extract(ctx), B::extract(ctx), C::extract(ctx));
    }
}

impl<F, A, B, C, D> Handler<(A, B, C, D)> for F
where
    F: Fn(A, B, C, D),
    A: FromContext,
    B: FromContext,
    C: FromContext,
    D: FromContext,
{
    fn call(self, ctx: &CmdContext) {
        (self)(
            A::extract(ctx),
            B::extract(ctx),
            C::extract(ctx),
            D::extract(ctx)
        );
    }
}

impl<F, A, B, C, D, E> Handler<(A, B, C, D, E)> for F
where
    F: Fn(A, B, C, D, E),
    A: FromContext,
    B: FromContext,
    C: FromContext,
    D: FromContext,
    E: FromContext,
{
    fn call(self, ctx: &CmdContext) {
        (self)(
            A::extract(ctx),
            B::extract(ctx),
            C::extract(ctx),
            D::extract(ctx),
            E::extract(ctx)
        );
    }
}

impl<F, A, B, C, D, E, G> Handler<(A, B, C, D, E, G)> for F
where
    F: Fn(A, B, C, D, E, G),
    A: FromContext,
    B: FromContext,
    C: FromContext,
    D: FromContext,
    E: FromContext,
    G: FromContext,
{
    fn call(self, ctx: &CmdContext) {
        (self)(
            A::extract(ctx),
            B::extract(ctx),
            C::extract(ctx),
            D::extract(ctx),
            E::extract(ctx),
            G::extract(ctx)
        );
    }
}

impl<F, A, B, C, D, E, G, H> Handler<(A, B, C, D, E, G, H)> for F
where
    F: Fn(A, B, C, D, E, G, H),
    A: FromContext,
    B: FromContext,
    C: FromContext,
    D: FromContext,
    E: FromContext,
    G: FromContext,
    H: FromContext,
{
    fn call(self, ctx: &CmdContext) {
        (self)(
            A::extract(ctx),
            B::extract(ctx),
            C::extract(ctx),
            D::extract(ctx),
            E::extract(ctx),
            G::extract(ctx),
            H::extract(ctx)
        );
    }
}

impl<F, A, B, C, D, E, G, H, I> Handler<(A, B, C, D, E, G, H, I)> for F
where
    F: Fn(A, B, C, D, E, G, H, I),
    A: FromContext,
    B: FromContext,
    C: FromContext,
    D: FromContext,
    E: FromContext,
    G: FromContext,
    H: FromContext,
    I: FromContext,
{
    fn call(self, ctx: &CmdContext) {
        (self)(
            A::extract(ctx),
            B::extract(ctx),
            C::extract(ctx),
            D::extract(ctx),
            E::extract(ctx),
            G::extract(ctx),
            H::extract(ctx),
            I::extract(ctx)
        );
    }
}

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
