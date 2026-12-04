package p

class C1 {
    @Suppress("ForbiddenComment")
    fun member() = Unit; // TODO: 1 expression body, semicolon
}

class C2 {
    @Suppress("ForbiddenComment")
    fun member() {}; // TODO: 2 block body, semicolon
}

class C3 {
    @Suppress("ForbiddenComment")
    val member = 1; // TODO: 3 property, semicolon
}

class C4 {
    @Suppress("ForbiddenComment")
    fun member() = Unit; // TODO: 4 expression body, semicolon, then a member
    fun other() = Unit
}

@Suppress("ForbiddenComment")
fun top() = Unit; // TODO: 5 top level

fun local() {
    @Suppress("ForbiddenComment")
    fun inner() = Unit; // TODO: 6 local
    @Suppress("ForbiddenComment")
    val v = 1; // TODO: 7 local property
    @Suppress("ForbiddenComment")
    println(); // TODO: 8 annotated expression
}

class C9 {
    @Suppress("ForbiddenComment")
    class Nested; // TODO: 9 nested class, semicolon
}

class C10 {
    @Suppress("ForbiddenComment")
    typealias X = Int; // TODO: 10
    @Suppress("ForbiddenComment")
    init {}; // TODO: 11
    @Suppress("ForbiddenComment")
    constructor(); // TODO: 12
    @Suppress("ForbiddenComment")
    object O; // TODO: 13
}
