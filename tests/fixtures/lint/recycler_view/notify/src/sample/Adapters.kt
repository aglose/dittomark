package sample

import android.view.View
import android.view.ViewGroup
import android.widget.BaseAdapter
import androidx.recyclerview.widget.ListAdapter
import androidx.recyclerview.widget.DiffUtil
import androidx.recyclerview.widget.RecyclerView
import androidx.recyclerview.widget.RecyclerView.Adapter

class VH(v: View) : RecyclerView.ViewHolder(v)

class Ad : RecyclerView.Adapter<VH>() {
    var items = listOf<String>()
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount() = items.size
    override fun onBindViewHolder(holder: VH, position: Int) {}
    fun set(l: List<String>) {
        items = l
        notifyDataSetChanged()
        this.notifyDataSetChanged()
        listOf(1).forEach { notifyDataSetChanged() }
        val r = Runnable { notifyDataSetChanged() }
        notifyItemChanged(0)
        fun local() { notifyDataSetChanged() }
    }
    val refresh = { notifyDataSetChanged() }
}

class Ad2 : Adapter<VH>() {
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount() = 0
    override fun onBindViewHolder(holder: VH, position: Int) {}
    fun set() { notifyDataSetChanged() }
}

class Ad3 : androidx.recyclerview.widget.RecyclerView.Adapter<VH>() {
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount() = 0
    override fun onBindViewHolder(holder: VH, position: Int) {}
    fun set() { notifyDataSetChanged() }
}

class Base : BaseAdapter() {
    override fun getCount() = 0
    override fun getItem(p: Int): Any = p
    override fun getItemId(p: Int) = 0L
    override fun getView(p: Int, v: View?, g: ViewGroup?): View = v!!
    fun set() { notifyDataSetChanged() }
}

class NotAnAdapter {
    fun notifyDataSetChanged() {}
    fun set() { notifyDataSetChanged() }
}

fun makeAdapter() = object : RecyclerView.Adapter<VH>() {
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount() = 0
    override fun onBindViewHolder(holder: VH, position: Int) { notifyDataSetChanged() }
}

object Named : RecyclerView.Adapter<VH>() {
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount() = 0
    override fun onBindViewHolder(holder: VH, position: Int) { notifyDataSetChanged() }
}

fun makeAdapter2(): RecyclerView.Adapter<VH> {
    val a = object : RecyclerView.Adapter<VH>() {
        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
        override fun getItemCount() = 0
        override fun onBindViewHolder(holder: VH, position: Int) {
            notifyDataSetChanged()
        }
    }
    return a
}
