package test.pkg

import androidx.annotation.EmptySuper

open class EmptyBase {
    @EmptySuper
    open fun onEmpty() {
    }

    open fun onNormal() {
    }
}

class BadSub : EmptyBase() {
    override fun onEmpty() {
        super.onEmpty()
    }

    override fun onNormal() {
        super.onNormal()
    }
}

class GoodSub : EmptyBase() {
    override fun onEmpty() {
        // no super call
    }
}

open class NonEmptyMid : EmptyBase() {
    override fun onEmpty() {
        println("non-empty")
    }
}

class GrandSub : NonEmptyMid() {
    override fun onEmpty() {
        super.onEmpty()
    }
}
