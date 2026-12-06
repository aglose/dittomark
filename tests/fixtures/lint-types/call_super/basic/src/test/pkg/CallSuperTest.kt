package test.pkg

import android.app.Activity
import android.content.Context
import android.os.Bundle
import android.view.View
import androidx.annotation.CallSuper

class BadActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
    }
}

class GoodActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
    }
}

class DoubleSuperActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        super.onCreate(savedInstanceState)
    }
}

class BranchSuperActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        if (savedInstanceState == null) {
            super.onCreate(null)
        } else {
            super.onCreate(savedInstanceState)
        }
    }
}

class BadView(context: Context) : View(context) {
    override fun onDetachedFromWindow() {
    }
}

class GoodView(context: Context) : View(context) {
    override fun onDetachedFromWindow() {
        super.onDetachedFromWindow()
    }
}

open class Base {
    @CallSuper
    open fun init() {
    }

    open fun optional() {
    }
}

open class Mid : Base() {
    override fun init() {
        super.init()
    }
}

class BadChild : Base() {
    override fun init() {
    }

    override fun optional() {
    }
}

class BadGrandChild : Mid() {
    override fun init() {
    }
}

class GoodGrandChild : Mid() {
    override fun init() {
        super.init()
    }
}

abstract class AbstractChild : Base() {
    abstract override fun init()
}

fun anonymousOverride(): Base = object : Base() {
    override fun init() {
    }
}
