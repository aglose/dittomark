package foo

import android.content.Context
import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import androidx.appcompat.app.AppCompatDialogFragment
import androidx.fragment.app.DialogFragment
import androidx.fragment.app.Fragment

class TestFragment : DialogFragment() {
    override fun onCreateView(inflater: LayoutInflater, container: ViewGroup?, savedInstanceState: Bundle?): View? {
        val li = LayoutInflater.from(requireContext())
        val view = LayoutInflater.from(requireContext()).inflate(android.R.layout.simple_list_item_1, container, false)
        run { android.view.LayoutInflater.from(context) }
        val r = object : Runnable {
            override fun run() {
                LayoutInflater.from(requireContext())
            }
        }
        return view
    }

    companion object {
        fun make(c: Context) = LayoutInflater.from(c)
    }

    inner class Inner {
        fun make(c: Context) = LayoutInflater.from(c)
    }

    val prop = LayoutInflater.from(null)
}

class NotDialog : Fragment() {
    fun make(c: Context) = LayoutInflater.from(c)
}

class AppCompat : AppCompatDialogFragment() {
    fun make(c: Context) = LayoutInflater.from(c)
}

class SecondaryOnly : java.io.Serializable, DialogFragment {
    constructor() : super()

    fun make(c: Context) = LayoutInflater.from(c)
}

class Qualified : androidx.fragment.app.DialogFragment() {
    fun make(c: Context) = LayoutInflater.from(c)
}

fun topLevel(c: Context) = LayoutInflater.from(c)

// UAST visits a primary constructor property's default value twice.
class Defaults(val x: Any? = LayoutInflater.from(null), y: Any? = LayoutInflater.from(null)) : DialogFragment()
