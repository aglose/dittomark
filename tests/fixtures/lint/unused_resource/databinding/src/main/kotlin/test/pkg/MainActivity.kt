package test.pkg

import android.app.Activity
import android.os.Bundle
import test.pkg.databinding.BoundBinding

class Vm(val flag: Boolean, val count: Int, var text: String)

class PlainViewBinding

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val binding = BoundBinding.inflate()
        println("$binding ${PlainViewBinding()}")
    }
}
