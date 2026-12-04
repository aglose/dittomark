package sample

import android.annotation.SuppressLint
import android.view.View
import android.view.ViewGroup
import android.widget.ArrayAdapter
import androidx.recyclerview.widget.RecyclerView

class AVH(v: View) : RecyclerView.ViewHolder(v)

abstract class Base : RecyclerView.Adapter<AVH>() {
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): AVH = AVH(parent)
    override fun getItemCount() = 0
    override fun onBindViewHolder(holder: AVH, position: Int) {}
}

// UAST visits these init blocks twice.
class Twice(val n: Int = 0) : RecyclerView.Adapter<AVH>() {
    init { notifyDataSetChanged() }
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): AVH = AVH(parent)
    override fun getItemCount() = n
    override fun onBindViewHolder(holder: AVH, position: Int) {}
}

class Shadow : RecyclerView.Adapter<AVH>() {
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): AVH = AVH(parent)
    override fun getItemCount() = 0
    override fun onBindViewHolder(holder: AVH, position: Int) {
        fun notifyDataSetChanged() {}
        notifyDataSetChanged()
    }
    fun other() {
        notifyDataSetChanged()
        val f = fun() { notifyDataSetChanged() }
        listOf(1).also { notifyDataSetChanged() }
    }
    @SuppressLint("NotifyDataSetChanged")
    fun suppressed() { notifyDataSetChanged() }
    @Suppress("NotifyDataSetChanged")
    fun suppressed2() { notifyDataSetChanged() }
    fun withArray(a: ArrayAdapter<String>) {
        a.run { notifyDataSetChanged() }
        a.let { notifyDataSetChanged() }
    }
    init {
        notifyDataSetChanged()
    }
    val p: Int get() { notifyDataSetChanged(); return 0 }
}
