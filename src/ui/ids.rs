/// Generates sequential i32 constants starting from a base value.
macro_rules! define_ids {
    (base = $base:expr; $($name:ident),+ $(,)?) => {
        define_ids!(@step $base; $($name),+);
    };
    (@step $n:expr; $name:ident) => {
        #[allow(dead_code)]
        pub const $name: i32 = $n;
    };
    (@step $n:expr; $name:ident, $($rest:ident),+) => {
        #[allow(dead_code)]
        pub const $name: i32 = $n;
        define_ids!(@step $n + 1; $($rest),+);
    };
}

define_ids! {
    base = 1001;
    ID_UI_WAKE,
    ID_REFRESH_PORTS,
}
