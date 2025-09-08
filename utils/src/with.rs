pub trait WithExt {
    fn with(self, apply: impl FnOnce(&mut Self)) -> Self;
}

impl<T> WithExt for T {
    fn with(self, apply: impl FnOnce(&mut Self)) -> Self {
        let mut this = self;
        apply(&mut this);
        this
    }
}
