package cases

fun locals(x: Int) {
    when (/* c */ lateinit val s = x) { else -> {} }
    when (
        // c
        lateinit val s = x
    ) { else -> {} }
    for (i in 1..2)
        // comment
        lateinit var inFor: String
    val l = {
        // comment in lambda
        lateinit var inLambda: String
        /* block */ lateinit var sameLine: String
        /** doc */ lateinit var docSameLine: String
        /** doc */
        // then plain
        lateinit var docThenPlain: String
        // plain
        /** then doc */
        lateinit var plainThenDoc: String
    }
    // comment
    @Suppress("x") lateinit var annotated: String
}

class Members {
    init {
        // comment in init
        lateinit var inInit: String
    }
    val g: Int
        get() {
            // comment in getter
            lateinit var inGetter: String
            return 1
        }
    constructor() {
        // comment in ctor
        lateinit var inCtor: String
    }
    fun f() {
        class Local {
            // member of a local class
            lateinit var member: String
        }
        val o = object {
            // member of an object literal
            lateinit var member: String
        }
    }
}
