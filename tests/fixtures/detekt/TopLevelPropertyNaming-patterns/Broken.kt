package broken

// Not valid Kotlin: what the rule does with properties the parser could not finish.
val = 5
val : Int = 6
private val : Int = 7
const val : Int = 8
val String. = 1
val String.`Ext Bad` get() = 1
val <T> = 2
val <T> T.Generic_Ext get() = 3
val Good.Receiver.Chain_ get() = 1
var Late_: Int; private set
val _priv get() = 1; private val __priv2 get() = 2
val Typed_ : @Suppress("x") Int = 1
val Delegated_ by lazy { 1 }
val Fun_Typed: (Int) -> Int = { it }
val Fun.Typed_Ext: (Int) -> Int get() = { it }
val
    _nextLine = 1
private val
    __nextLineTyped: Int = 1
