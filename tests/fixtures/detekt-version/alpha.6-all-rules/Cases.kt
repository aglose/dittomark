package cases

// RedundantConstructorKeyword: on by default from 2.0.0-alpha.7, off before.
class Point constructor(val x: Int, val y: Int)

// StringShouldBeRawString: on by default from 2.0.0-alpha.7, off before.
val windowsPath = "C:\\Users\\someone\\projects\\app"

fun destructure(values: List<Int>): Int {
    // DestructuringDeclarationWithTooManyEntries: maxDestructuringEntries is 3 before
    // 2.0.0-alpha.7 and 5 from it.
    val (a, b, c, d) = values
    return a + b + c + d
}

// EqualsWithHashCodeUseSameFields exists only from 2.0.0-alpha.7.
class Account(val id: Int, val name: String) {
    override fun equals(other: Any?): Boolean = other is Account && other.id == id

    override fun hashCode(): Int = name.hashCode()
}
