package t21.org.gradle.kotlin.dsl

import kotlin.reflect.KProperty

class Foo

operator fun <T> Foo.provideDelegate(
    thisRef: T,
    prop: KProperty<*>
) = lazy { "" }
