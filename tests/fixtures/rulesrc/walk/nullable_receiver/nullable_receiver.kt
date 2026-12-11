// Issues 0 and 82: a nullable receiver keeps its `?`; `Type?::member`.
fun String?.foo() {}
fun (Int.(String) -> Unit)?.fn2() {}
fun @Ann List<String>?.bar() {}
val Int?.x get() = 1
val e = Foo?::bar
val f: Int?.(Foo) -> Bar = x
val g = a?.b?.c
