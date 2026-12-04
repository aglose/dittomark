package com.example

import androidx.compose.runtime.Composable

// A getter that is written out is named `getFoo` to lint, whatever the property is called:
// reported when it returns Unit, never when it returns a value.
val unitProp: Unit
    @Composable get() = Unit

val UnitProp: Unit
    @Composable get() = Unit

val intProp: Int
    @Composable get() = 1

val IntProp: Int
    @Composable get() = 1

val nullableUnit: Unit?
    @Composable get() = null

val isFlag: Unit
    @Composable get() = Unit

val blockGetter: Unit
    @Composable get() {
        return Unit
    }

val String.extProp: Unit
    @Composable get() = Unit

val <T> List<T>.GenericExtProp: Unit
    @Composable get() = Unit

// The type written on the getter instead of the property.
val getterTyped
    @Composable get(): Unit = Unit

val GetterTypedInt
    @Composable get(): Int = 1

// `@get:` on the property is the same annotation.
@get:Composable
val annotatedGetter: Unit
    get() = Unit

@get:Composable
val AnnotatedGetterInt: Int
    get() = 1

@get:[Composable JvmName("listed")]
val listedGetter: Unit
    get() = Unit

// Other use-site targets are not the getter.
@field:Composable
val fieldTarget: Unit = Unit

@property:Composable
val PropertyTargetInt: Int = 1

// A getter the compiler generates is named as the property.
@get:Composable
val NoAccessorInt: Int = 1

@get:Composable
val noAccessorInt: Int = 1

@get:Composable
val noAccessorUnit: Unit = Unit

@get:Composable
val NoAccessorUnit: Unit = Unit

@get:Composable
lateinit var LateInit: String

@get:Composable
val Delegated: Int by lazy { 1 }

@get:Composable
var MutableInt: Int = 1

@get:Composable
var PrivateSetInt: Int = 1
    private set

// `@JvmName` renames the getter.
@get:Composable
@get:JvmName("Renamed")
val renamedInt: Int
    get() = 1

@get:Composable
@get:JvmName("renamed")
val renamedUnit: Unit
    get() = Unit

val RenamedOnAccessor: Unit
    @Composable @JvmName("Renamed2") get() = Unit

val renamedOnAccessorInt: Int
    @Composable @JvmName("Renamed3") get() = 1

val renamedLowerOnAccessor: Unit
    @Composable @JvmName("renamed4") get() = Unit

@get:Composable
@get:JvmName("Renamed5")
val renamedDefaultUnit: Unit = Unit

// No getter is generated for these.
@get:Composable
private val privateDefaultGetter: Unit = Unit

@get:Composable
private val PrivateDefaultInt: Int = 1

@get:Composable
private lateinit var PrivateLate: String

@get:Composable
private var PrivateVar: Int = 1

@get:Composable
private var PrivateWithSetter: Int = 1
    set(value) {
        field = value
    }

@get:Composable
const val ConstInt: Int = 1

// But a private getter that is written out, or a delegated private property, has one.
private val privateExplicitGetter: Unit
    @Composable get() = Unit

@get:Composable
private val PrivateDelegated: Int by lazy { 1 }

@get:Composable
internal val InternalDefaultInt: Int = 1

// A setter next to the getter changes nothing.
var withSetter: Unit
    @Composable get() = Unit
    set(value) {}

var IntWithSetter: Int
    @Composable get() = 1
    set(value) {}

// Not composable.
val plain: Unit
    get() = Unit

val Plain: Int
    @JvmName("Other") get() = 1
