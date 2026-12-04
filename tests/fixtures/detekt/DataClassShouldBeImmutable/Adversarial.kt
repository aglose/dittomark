// Adversarial cases: comment binding on parameters and properties, odd shapes.
package adversarial

annotation class Ann

data class Params(
    /** doc */ // plain after doc
    var a: Int,
    // plain
    /** doc after plain */
    var b: Int,
    /** doc */ /* block */ var c: Int,
    /* block */ /** doc */ var d: Int,
    @Ann /** doc inside */ var e: Int,
    var f: Int /** trailing doc */,
    /**/ var g: Int,
    /***/ var h: Int,
    /** a */ /** b */ var i: Int,
)

data class Body(val x: Int) {
    /** doc */ // plain after doc
    var a = 1
    // plain
    /** doc after plain */
    var b = 1
    /** a */ /** b */ var c = 1
    var d = 1; var e = 2
    /** doc */ @Ann var f = 1
    companion object { var inCompanion = 1 }
    init { var local = 1 }
    object O { var inObject = 1 }
    fun m() { var local = 1 }
    @Suppress("DataClassShouldBeImmutable") var suppressed = 1
    var g: Int = 1 /** trailing */
}

data class `Back Ticked`(var x: Int)
data class WithCtor constructor(/** d */ var x: Int)
data class WithAnnotatedCtor @Ann constructor(
    // c
    var x: Int,
)
data object DataObject { var x = 1 }
class NotData(var x: Int) { var y = 1 }
data class Generic<T>(var t: T)
fun local() { data class Local(var x: Int) { var y = 1 } }
val literal = object { data class InLiteral(var x: Int) }
data class Nested(val x: Int) { data class Deeper(var y: Int) }
