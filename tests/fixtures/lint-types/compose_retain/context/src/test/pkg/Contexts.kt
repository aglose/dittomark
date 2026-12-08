package test.pkg

import android.app.Activity
import android.app.Dialog
import android.content.Context
import android.content.res.Resources
import android.util.SparseArray
import android.view.View
import android.view.Window
import android.widget.TextView
import androidx.collection.ArraySet
import androidx.collection.LruCache
import androidx.collection.ScatterMap
import androidx.compose.runtime.Composable
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.retain.retain as keep
import androidx.fragment.app.Fragment
import androidx.lifecycle.LiveData
import androidx.lifecycle.MutableLiveData
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.flowOf

class Holder(val context: Context)
class MyView(context: Context) : TextView(context)
class Box<T>(val t: T)
class ContextList : ArrayList<Context>()

@Composable
fun Use(
    context: Context,
    activity: Activity,
    view: View,
    tv: TextView,
    window: Window,
    resources: Resources,
    fragment: Fragment,
    dialog: Dialog,
    nullable: Context?,
    any: Any,
    holder: Holder,
    flag: Boolean,
) {
    retain { context }
    retain { activity }
    retain { view }
    retain { tv }
    retain { MyView(context) }
    retain { window }
    retain { resources }
    retain { fragment }
    retain { dialog }
    retain { nullable }
    retain { any }
    retain { holder }
    retain { holder.context }
    retain<Any> { context }
    keep { context }
    androidx.compose.runtime.retain.retain { view }
    retain { listOf(context) }
    retain { mutableListOf(view) }
    retain { listOf<Context?>(context) }
    retain { setOf(activity) }
    retain { mapOf("a" to view) }
    retain { mapOf(view to 1) }
    retain { "a" to context }
    retain { Pair(1, view) }
    retain { Triple(1, 2, view) }
    retain { Result.success(view) }
    retain { arrayOf(context) }
    retain { Box(context) }
    retain { ContextList() }
    retain { ArrayList<View>() }
    retain { HashMap<String, View>() }
    retain { listOf(listOf(view)) }
    retain { listOf(Box(view)) }
    retain { listOf(1) }
    retain { flowOf(view) }
    retain { MutableStateFlow(view) }
    retain<StateFlow<View>> { MutableStateFlow(view) }
    retain<Flow<View>> { MutableStateFlow(view) }
    retain { SparseArray<View>() }
    retain { ArraySet<View>() }
    retain { LruCache<String, View>(1) }
    retain<ScatterMap<String, View>?> { null }
    retain { MutableLiveData(view) }
    retain<LiveData<View>> { MutableLiveData(view) }
    retain<List<*>> { listOf(view) }
    retain<List<out View>> { listOf(view) }
    retain<MutableList<in View>> { mutableListOf(view) }
    retain { if (flag) context else null }
    retain { if (flag) context else view }
    retain { java.util.ArrayList<Context>() }
    retain { lazy { context } }
    retain { { context } }
    retain(context) { 1 }
    retain(view, 1) { 1 }
    retain(1, view) { 1 }
    retain(listOf(context)) { 1 }
    retain(holder) { 1 }
    retain(nullable) { 1 }
    retain(context, view) { 1 }
    retain(keys = arrayOf(context)) { 1 }
    retain(*arrayOf(context)) { 1 }
    retain(context) { view }
    keep(view) { 1 }
    retain(context as Any) { 1 }
    retain("a" to context) { 1 }
    retain(calculation = { context })
    retain(activity, calculation = { 1 })
}

@Composable
fun <T : Context> Generic(t: T) {
    retain { t }
    retain(t) { 1 }
}

@Suppress("RetainLeaksContext")
@Composable
fun Suppressed(context: Context) {
    retain { context }
}
