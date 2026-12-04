package test.pkg

import android.app.Activity
import android.os.Bundle

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.main)
        println(listOf(R.color.selector, R.anim.fade, R.transition.move, R.menu.menu))
    }
}
