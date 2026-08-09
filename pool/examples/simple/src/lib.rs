use serum_pool::{Pool, declare_pool_entrypoint};

enum SimplePool {}

impl Pool for SimplePool {}

#[cfg(not(feature = "no-entrypoint"))]
declare_pool_entrypoint!(SimplePool);
