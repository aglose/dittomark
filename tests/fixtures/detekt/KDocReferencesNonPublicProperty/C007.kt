/**
 * Comment
 * [prop1] - public property
 * [A.B.prop2] - public property
 * [C.prop3] - public property
 */
open class Test {
    protected val prop1 = 0
    object A {
        object B {
            val nonReferencedProp = 0
            val prop2 = 0
        }
    }
    object C {
        val prop3 = 0
    }
}
