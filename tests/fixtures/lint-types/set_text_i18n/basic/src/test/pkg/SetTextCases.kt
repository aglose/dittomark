package test.pkg

import android.content.res.Resources
import android.widget.Button
import android.widget.TextView

class FakeView {
    fun setText(s: CharSequence) {}
    var text: CharSequence = ""
}

fun testSetTextI18n(
    tv: TextView,
    btn: Button,
    fake: FakeView,
    res: Resources,
    name: String,
    count: Int,
) {
    // Hardcoded string literals
    tv.setText("Hello World")
    tv.setText("Hello")
    tv.setText("")
    tv.setText("123")
    tv.setText("---")
    tv.setText("a")
    tv.setText("OK")
    tv.setText("Hello, world!")

    // Subclass of TextView
    btn.setText("Click Me")

    // Kotlin property syntax `tv.text = ...`
    tv.text = "Hello World"
    tv.text = "Hello $name"
    tv.text = "Hello " + name

    // Concatenation & templates
    tv.setText("Hello " + name)
    tv.setText(name + "!")
    tv.setText("foo" + "bar")
    tv.setText("Hello $name")
    tv.setText("$name")
    tv.setText("Count: $count")
    tv.setText(Integer.toString(count))
    tv.setText(count.toString())

    // Allowed: resource / variable / non-TextView
    tv.setText(res.getString(0))
    tv.setText(name)
    tv.setText(0)
    fake.setText("Hello World")
    fake.setText("Hello " + name)
    fake.text = "Hello World"
}
