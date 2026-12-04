package app.pkg

annotation class Res(val value: Int)
annotation class Multi(val a: Int, val b: Int = 0)
annotation class Arr(val ids: IntArray)

@Res(R.string.app_name)
class One

@Multi(a = R.id.text, b = android.R.id.text1)
class Two

@Arr(ids = [R.id.text, R.id.other])
class Three

class Four {
    @Res(R.drawable.icon)
    fun f(@Res(R.mipmap.ic) x: Int) {}

    @field:Res(R.anim.fade)
    val v = 1
}

@Res(value = R.plurals.items)
fun g() {}

@Suppress("R.string.x")
fun h() {}

@Multi(R.integer.one, R.bool.yes)
fun i() {}

@Res(F)
fun j() {}
