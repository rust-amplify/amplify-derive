#[derive(Error)]
struct Failure<T: Debug>(T);

#[derive(Error)]
struct Simple;
