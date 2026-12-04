package foo

import android.app.AlertDialog
import android.app.Dialog
import android.content.DialogInterface
import android.os.Bundle
import androidx.fragment.app.DialogFragment

// The detector's own tests.
class TestDialog : DialogFragment() {
    override fun onCreateDialog(savedInstanceState: Bundle?): Dialog {
        val dialog = AlertDialog.Builder(requireActivity())
        val d = dialog.create()
        d.setOnDismissListener { }
        d.setOnCancelListener { }
        return d
    }

    override fun onCancel(dialog: DialogInterface) {
        super.onCancel(dialog)
    }
}

class CleanDialog : DialogFragment() {
    override fun onCreateDialog(savedInstanceState: Bundle?): Dialog {
        val dialog = AlertDialog.Builder(requireActivity())
        return dialog.create()
    }

    override fun onDismiss(dialog: DialogInterface) {
        super.onDismiss(dialog)
    }
}

// Outside onCreateDialog: not reported.
class OtherMethods : DialogFragment() {
    fun setUp(d: Dialog) {
        d.setOnCancelListener { }
        d.setOnDismissListener(null)
    }

    val listener = Dialog(requireContext()).setOnCancelListener { }
}

// Everything in the body counts: lambdas, local functions, object literals, any receiver.
class Nested : DialogFragment() {
    override fun onCreateDialog(savedInstanceState: Bundle?): Dialog {
        val d = Dialog(requireContext())
        d.apply { setOnCancelListener { } }
        fun local() {
            d.setOnDismissListener(null)
        }
        val r = object : Runnable {
            override fun run() {
                d.setOnCancelListener(null)
            }
        }
        listOf(d).forEach { it.setOnDismissListener { } }
        return d
    }

    // Another method of that name, with a default value that is not its body.
    fun onCreateDialog(x: Int, y: Any? = Dialog(requireContext()).setOnCancelListener { }): Dialog {
        return Dialog(requireContext()).also { it.setOnDismissListener(null) }
    }
}

// A DialogFragment object literal inside onCreateDialog: its calls are in both bodies.
class Twice : DialogFragment() {
    override fun onCreateDialog(savedInstanceState: Bundle?): Dialog {
        val inner = object : DialogFragment() {
            override fun onCreateDialog(savedInstanceState: Bundle?): Dialog {
                val d = Dialog(requireContext())
                d.setOnCancelListener(null)
                return d
            }
        }
        return Dialog(requireContext())
    }
}

// Only the first supertype's name counts, as written.
class InterfaceFirst : java.io.Serializable, DialogFragment() {
    override fun onCreateDialog(savedInstanceState: Bundle?): Dialog {
        val d = Dialog(requireContext())
        d.setOnCancelListener(null)
        return d
    }
}

class Qualified : androidx.fragment.app.DialogFragment() {
    override fun onCreateDialog(savedInstanceState: Bundle?): Dialog {
        val d = Dialog(requireContext())
        d.setOnCancelListener(null)
        return d
    }
}

class Subclass : androidx.appcompat.app.AppCompatDialogFragment() {
    override fun onCreateDialog(savedInstanceState: Bundle?): Dialog {
        val d = Dialog(requireContext())
        d.setOnCancelListener(null)
        return d
    }
}

typealias DF = DialogFragment

class ThroughAlias : DF() {
    override fun onCreateDialog(savedInstanceState: Bundle?): Dialog {
        val d = Dialog(requireContext())
        d.setOnDismissListener(null)
        return d
    }
}

// A name, not a resolved class: any class called DialogFragment.
class OwnBase {
    open class DialogFragment {
        open fun onCreateDialog(): Any = Unit
    }

    class Own : DialogFragment() {
        override fun onCreateDialog(): Any {
            val d: Dialog? = null
            d?.setOnDismissListener(null)
            return Unit
        }
    }
}
