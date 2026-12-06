package test.pkg

import androidx.annotation.DeprecatedSinceApi

open class ApiHolder {
    @DeprecatedSinceApi(api = 24)
    fun oldFun() {}

    @DeprecatedSinceApi(api = 28, message = "use newFun instead")
    open fun replaceMe() {}

    @DeprecatedSinceApi(api = 29, message = "too new")
    fun stillNeeded() {}
}

@DeprecatedSinceApi(api = 21, message = "old class")
class OldClass {
    fun inner() {}
}

class ChildHolder : ApiHolder() {
    override fun replaceMe() {}
}

fun test(h: ApiHolder, refHolder: OldClass?) {
    h.oldFun()
    h.replaceMe()
    h.stillNeeded()
    val ref = h::oldFun
    ref()
    val x = OldClass()
    x.inner()
    val y: OldClass? = refHolder
}
