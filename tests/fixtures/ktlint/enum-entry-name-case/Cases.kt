package fixtures

enum class E {
    FOO,
    Bar,
    baz,
    FOO_BAR,
    FooBar,
    Foo_Bar,
    _FOO,
    F1,
    `QUOTED`,
    `quoted`,
    ÉCLAIR,
    éclair,
    /** Doc comment. */
    lowerWithDoc,
    // A line comment.
    lowerWithComment,
    @Deprecated("x")
    lowerAnnotated,
    lowerWithBody {
        override fun toString() = "x"
    },
    @Suppress("ktlint:standard:enum-entry-name-case")
    suppressed,
    @Suppress("EnumEntryName")
    suppressedToo,
    A,
    a;

    fun f() = 1
}

enum class Args(val v: Int) { one(1), Two(2), THREE(3) }
