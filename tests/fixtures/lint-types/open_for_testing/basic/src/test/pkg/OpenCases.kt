package test.pkg

import androidx.annotation.OpenForTesting

@OpenForTesting
open class OpenBase {
    @OpenForTesting
    open fun openFun() {}

    open fun normalFun() {}
}

class BadSub : OpenBase() {
    override fun openFun() {}
    override fun normalFun() {}
}

open class RegularBase {
    @OpenForTesting
    open fun onlyMethodOpen() {}
}

class BadMethodSub : RegularBase() {
    override fun onlyMethodOpen() {}
}
