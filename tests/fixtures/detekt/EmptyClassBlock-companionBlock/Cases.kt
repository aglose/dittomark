package cases

// `companion { }` blocks (a Kotlin 2.3 preview) are not declarations: a class body holding only
// them is empty to detekt.
class OnlyCompanionBlock {
    companion {
    }
}

class CompanionBlockAndMember {
    companion {
        fun f() {}
    }
    val a = 1
}

class EmptyBody {
}
