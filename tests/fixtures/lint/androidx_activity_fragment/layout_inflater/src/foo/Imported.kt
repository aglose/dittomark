package foo

import android.content.Context
import android.view.LayoutInflater.from
import android.view.LayoutInflater as LI
import androidx.fragment.app.DialogFragment

class ImportedFrom : DialogFragment() {
    fun a(c: Context) = from(c)
    fun b(c: Context) = LI.from(c)
}
