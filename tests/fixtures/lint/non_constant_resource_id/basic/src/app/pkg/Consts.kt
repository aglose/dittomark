package app.pkg

const val A = R.string.app_name
const val B: Int = R.layout.main
const val C = android.R.string.ok
const val D = app.pkg.R.id.text
const val E = R.foo.bar
const val F = 3
val G = R.string.app_name
const val H = (R.string.app_name)
const val I = R.string.app_name + 1
const val J = A
const val K = G
const val L = R.styleable.Foo
const val M = R.string
const val N = other.R.drawable.icon

object Holder {
    const val O = R.color.red
    val P = R.color.red
    private const val Q = R.dimen.margin
}

class WithCompanion {
    companion object {
        const val S = R.raw.sound
    }
}
