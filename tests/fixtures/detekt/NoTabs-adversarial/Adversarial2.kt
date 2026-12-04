package nt

class Holder {
    @Suppress("NoTabs")
    val a = 1	// trailing on a
    @Suppress("NoTabs")
    val b = 1	/* block */	// two
    @Suppress("NoTabs")
    fun c() = 1	
    @Suppress("NoTabs")
    fun d() {
    }	/* after body */
}

class Holder2 {
    // leading	
    @Suppress("NoTabs")
    val e = 1
    /** doc */	
    @Suppress("NoTabs")
    val f = 1
    /* block */	@Suppress("NoTabs") val g = 1
}

@Suppress("NoTabs")
fun params(
    a: Int,	// trailing param comment
    /** doc */	b: Int,
    // plain	
    c: Int,
) {
    val local = 1	// local trailing
    /** d */	val local2 = 2
    // p	
    val local3 = 3
}

fun params2(
    @Suppress("NoTabs") a: Int,	// trailing param comment
    /** doc */	@Suppress("NoTabs") b: Int,
) {
    @Suppress("NoTabs") val local = 1	// local trailing
    /** d */	@Suppress("NoTabs") val local2 = 2
    // p	
    @Suppress("NoTabs") val local3 = 3
    @Suppress("NoTabs") val l4 = listOf(1,	2)
    @Suppress("NoTabs") val l5 = "${	1}"
    val l6 = """	raw ${	2} $l5	"""
    val l7 = '	'
    val l8 = "	"
    val l9 = {	x: Int	->	x }
    val l10 = 1 +	// c
        2
}

class Holder3 {
    @Suppress("NoTabs")
    var p: Int = 1
        get() = 1	// accessor trailing
        set(v) {}	/* setter trailing */
    @Suppress("NoTabs")
    enum class E {
        A,	// entry
        B	
    }
}

enum class E2 {
    @Suppress("NoTabs") A,	// entry trailing
    @Suppress("NoTabs") B	/* b */,
    C
}

import	x
