package p2

class C1 {
    val p: Int
        @Suppress("ForbiddenComment")
        get() = 1; // TODO: 1 getter with expression body
}

class C2 {
    val p: Int
        @Suppress("ForbiddenComment")
        get() { return 1 }; // TODO: 2 getter with block body
}

class C3 {
    @Suppress("ForbiddenComment")
    val p: Int
        get() { return 1 }; // TODO: 3 property with getter with block body
}

class C4 {
    val f = @Suppress("ForbiddenComment") fun() = 1; // TODO: 4 anonymous function
}

class C5 {
    @Suppress("ForbiddenComment")
    val p = 1
    ; // TODO: 5 semicolon on the next line
}

class C6 {
    @Suppress("ForbiddenComment")
    val p = 1 /* TODO: 6 before the semicolon */;
}

class C7 {
    @Suppress("ForbiddenComment")
    fun f() = 1
    ; // TODO: 7 function, semicolon on the next line
}

class C8 {
    @Suppress("ForbiddenComment")
    val p by lazy { 1 }; // TODO: 8 delegate
    @Suppress("ForbiddenComment")
    var q: Int; // TODO: 9 no initializer
    @Suppress("ForbiddenComment")
    abstract fun f(); // TODO: 10 no body
}

fun local() {
    val f = @Suppress("ForbiddenComment") fun() = 1; // TODO: 11 local anonymous function
    @Suppress("ForbiddenComment")
    val (a, b) = 1 to 2; // TODO: 12 destructuring
}

@Suppress("ForbiddenComment")
val top = 1; // TODO: 13 top-level property

@Suppress("ForbiddenComment")
typealias T = Int; // TODO: 14 top-level alias
