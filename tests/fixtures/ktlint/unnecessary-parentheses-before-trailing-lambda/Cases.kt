fun f(list: List<Int>) {
    list.forEach() { it }
    list.forEach( ) { it }
    list.forEach(/* c */) { it }
    list.forEach() /* c */ { it }
    list.forEach()
    { it }
    list.forEach {
        it
    }
    list.forEach(1) { it }
    list.map() { it }.filter() { it > 1 }
    run() { 1 }
    foo()() { 1 }
    foo { 1 }() { 2 }
    foo { 1 }()
    foo()
    foo(){ 1 }
    foo()  { 1 }
    list.fold(1) { a, b -> a + b }
    list.fold() { a -> a }
    list.let() label@{ it }
    foo<Int>() { 1 }
    foo()?.let() { it }
    a.b.c() { 1 }
    (foo)() { 1 }
    foo()[0]() { 1 }
    this.foo() { 1 }
    super.foo() { 1 }
    val x = foo() { 1 }
    val y = Foo() { 1 }
    return list.map() { it }
}

class A : B() { }

class C() : D() {
    init {
        foo() { }
    }
}

@Ann() fun g() {}
@Ann() class H
fun i() = list.map() {
    it
}
