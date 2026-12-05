package c34

interface DataProvider<A>

class BooleanProvider : DataProvider<Boolean>

interface Foo {
    val isBar: BooleanProvider
}
