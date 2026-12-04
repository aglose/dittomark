package foo.own

import android.content.Context
import android.view.LayoutInflater

open class DialogFragment

// presentableText: the superclass's simple name, whichever DialogFragment it is.
class Mine : DialogFragment() {
    fun a(c: Context) = LayoutInflater.from(c)
}
