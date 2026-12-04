/**
 * Comment
 * [prop1] - non-public property
 * [A.prop2] - non-public property
 * [A.B.prop3] - non-public property
 * [A.C.prop4] - non-public property
 */
class Test {
    private val prop1 = 0

    object A {
        private val nonReferencedProp = 0
        private val prop2 = 0

        private object B {
            val prop3 = 0
        }
        object C {
            private val prop4 = 0
        }
    }
}
