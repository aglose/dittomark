package test.pkg

import androidx.annotation.UiThread
import test.java.JLeaves

class JavaCalls(val j: JLeaves) {
    @UiThread fun j1() { j.w(); JLeaves.sw() }
}

object JStatics {
    val js = JLeaves.sw()
}
