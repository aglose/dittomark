fun f() {
    Foo(1)
    @Ann { 2 }
    Baz(1)
    l@{ 3 }
    qux
    l@{ 4 }
    Foo<Int>()
    @A @B l@{ 5 }
}
