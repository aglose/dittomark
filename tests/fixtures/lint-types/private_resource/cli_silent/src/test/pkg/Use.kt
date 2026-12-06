package test.pkg
object R {
    object string {
        const val app_name = 1
    }
}
fun use(): Int = R.string.app_name
