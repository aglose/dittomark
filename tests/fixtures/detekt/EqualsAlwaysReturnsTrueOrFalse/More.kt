package cases.more

class P1 { override fun equals(other: Any?): Boolean = @Suppress("x") return true }
class P2 { override fun equals(other: Any?): Boolean { return true; } }
class P3 { override fun equals(other: Any?): Boolean { return if (other == null) true else false } }
class P4 { @Suppress("x") override fun equals(other: Any?): Boolean { @A @B return true } }
class P5 { override fun equals(other: Any?): Boolean { @A foo@ return true } }
class P6 { override fun equals(other: Any?): Boolean { foo@ @A return true } }
class P7 { override fun equals(other: Any?): Boolean { return true as Boolean } }
class P8 { override fun equals(other: Any?): Boolean { try { return true } finally {} } }
class P9 { override operator fun equals(other: Any?): Boolean { return true } }
class P10 { public final override fun equals(other: Any?) = true }
class P11 { override fun equals(other: Any?) = TRUE }
class P12 { override fun equals(other: Any?): Boolean { return true /* c */ } }
class P13 { override fun equals(other: Any?): Boolean { if (a) return true /* c */ ; return true } }
class P14 { override fun equals(other: Any?): Boolean { if (a) return@equals true; return true } }
class P15 { override fun equals(other: Any?): Boolean { if (a) return (true); return true } }
class P16 { override fun equals(other: Any?): Boolean { val x = fun(): Boolean { return true }; return true } }
class P17 { override fun equals(other: Any?): Boolean { val x = object { fun f(): Boolean { return false } }; return true } }
class P18 { override fun equals(other: Any?,): Boolean { return true } }
class P19<T> { override fun equals(other: Any?): Boolean where T : Any { return true } }
class P20 { context(Foo) override fun equals(other: Any?): Boolean { return true } }
class P21 { override fun equals(other: Any?): Boolean { @Suppress("EqualsAlwaysReturnsTrueOrFalse") return true } }
class P22 { override suspend fun equals(other: Any?): Boolean { return true } }
class P23 { override fun equals(other: kotlin.Any?) = true }
class P24 { override fun equals(other: Any?): Boolean { return true }; override fun equals(other: Any?): Boolean { return false } }
class P25 { override fun equals(other: Any?) = true; }
class P26 { override fun equals(other: Any?) = true as Boolean }
class P27 { override fun equals(other: Any?) = !true }
class P28 { override fun equals(other: Any?) =
    // comment
    true }
class P29 { override fun equals(other: Any?): Boolean { return true
    } }
class P30 { override fun equals(other: Any?): Boolean { { return true }; return true } }
class P31 { override fun equals(other: Any?): Boolean { if (a) { return } ; return true } }
class P32 { override fun equals(other: Any?): Boolean { return@P32 false } }
class P33 { override fun equals(other: Any?): Boolean { val x = a ?: return true; return true } }
class P34 { override fun equals(other: Any?): Boolean { val x = a ?: return false; return true } }
class P35 { override fun equals(other: Any?): Boolean { @A return false; @B return true } }
class P36 { override fun equals(other: Any?): Boolean { (return true) } }
class P37 { @Suppress("EqualsAlwaysReturnsTrueOrFalse") override fun equals(other: Any?) = true }
class P38 {
    /** Doc. */
    override fun equals(other: Any?) = true
}
class P39 { override fun equals(other: Any?): Boolean { return true }
    override fun hashCode(): Int = 1 }
class P40 { override fun equals(other: Any?) = when { else -> true } }
class P41 { override fun equals(other: Any?): Boolean = TODO() }
class P42 { override fun equals(other: Any?) = true ?: false }
class P43 { override fun equals(other: Any?) = 'c' }
class P44 { override fun equals(other: Any?) = 1.0 }
class P45 { abstract override fun equals(other: Any?): Boolean }
class P46 { override external fun equals(other: Any?): Boolean }
class P47 { override fun equals(other: Any?): Boolean {
        @Suppress("x")
        // comment
        return false
    } }
