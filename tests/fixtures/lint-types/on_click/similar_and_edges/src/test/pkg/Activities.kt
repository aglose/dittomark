package test.pkg

import android.app.Activity
import android.view.View
import androidx.appcompat.app.AppCompatActivity

class FirstCompatActivity : AppCompatActivity() {
    fun compatClick(v: View) {}
    fun myClickHandler(v: View) {}
    fun saveItem(v: View) {}
}

class SecondActivity : Activity() {
    fun saveItm(v: View) {}
}
