package p.funinterface

// A project's `fun interface` is a SAM type: `Fi<Void> { }` makes one.
fun interface Fi<T> { fun run(t: T?) }

fun make() {
    val f = Fi<Void> { }
    f.run(null)
}
