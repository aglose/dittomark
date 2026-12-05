package c69

import com.example.ignore_return_value.Foo

fun test(foo: Foo) {
    val map = mutableMapOf<String, Any>()
    map["some_key"] = foo.foo()
    map.put("another-key", foo.foo())
}
