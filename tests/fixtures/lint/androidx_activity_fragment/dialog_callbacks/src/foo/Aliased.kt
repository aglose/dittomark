package foo

import android.app.Dialog
import android.os.Bundle
import androidx.fragment.app.DialogFragment as Base

// An import alias: the name written is `Base`.
class Aliased : Base() {
    override fun onCreateDialog(savedInstanceState: Bundle?): Dialog {
        val d = Dialog(requireContext())
        d.setOnCancelListener(null)
        return d
    }
}
