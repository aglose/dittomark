package app.pkg

import android.content.Context
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.BaseAdapter

abstract class Base(val context: Context) : BaseAdapter() {
    val inflater: LayoutInflater = LayoutInflater.from(context)
    override fun getCount() = 0
    override fun getItem(position: Int): Any? = null
    override fun getItemId(position: Int) = 0L
}

class Unconditional(c: Context) : Base(c) {
    override fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
        return inflater.inflate(R.layout.item, null)
    }
}

class Elvis(c: Context) : Base(c) {
    override fun getView(position: Int, convertView: View?, parent: ViewGroup): View {
        val v = convertView ?: inflater.inflate(R.layout.item, parent, false)
        return v
    }
}

class WithIf(c: Context) : Base(c) {
    override fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
        var v = convertView
        if (v == null) {
            v = inflater.inflate(R.layout.item, null)
        }
        val child = inflater.inflate(R.layout.item, null)
        return v!!
    }
}

class WithWhen(c: Context) : Base(c) {
    override fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
        return when (convertView) {
            null -> inflater.inflate(R.layout.item, null)
            else -> convertView
        }
    }
}

class Two(c: Context) : Base(c) {
    override fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
        val a = inflater.inflate(R.layout.item, null)
        val b = LayoutInflater.from(context).inflate(R.layout.item, parent, false)
        View.inflate(context, R.layout.item, null)
        with(inflater) { this.inflate(R.layout.item, null) }
        inflater.inflate()
        val f = { inflater.inflate(R.layout.item, null) }
        return a
    }
}

class NullableInt(c: Context) : Base(c) {
    fun getView(position: Int?, convertView: View?, parent: ViewGroup?): View {
        return inflater.inflate(R.layout.item, null)
    }
    override fun getView(position: Int, convertView: View?, parent: ViewGroup?): View = TODO()
}

class Expression(c: Context) : Base(c) {
    override fun getView(position: Int, convertView: View?, parent: ViewGroup?): View = inflater.inflate(R.layout.item, null)
}

class Qualified(c: Context) : Base(c) {
    override fun getView(position: Int, convertView: android.view.View?, parent: android.view.ViewGroup?): android.view.View =
        inflater
            .inflate(R.layout.item, null)
}

class Other {
    fun getView(position: Int, convertView: View?, parent: ViewGroup?, x: Int): View? = null
    fun getView(position: Long, convertView: View?, parent: ViewGroup?): View? = LayoutInflater.from(null).inflate(0, null)
    suspend fun getView(position: Int, convertView: View, parent: ViewGroup): View? = LayoutInflater.from(null).inflate(0, null)
    fun Int.getView(position: Int, convertView: View, parent: ViewGroup): View? = LayoutInflater.from(null).inflate(0, null)
    fun getView(position: Int, convertView: View, parent: ViewGroup): View? = LayoutInflater.from(null).inflate(0, null)
}

class TakeIf(c: Context) : Base(c) {
    override fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
        return convertView.takeIf { it != null } ?: run { inflater.inflate(R.layout.item, null) }
    }
}

class ObjectInside(c: Context) : Base(c) {
    override fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
        val o = object {
            fun getView(position: Int, convertView: View?, parent: ViewGroup?): View = inflater.inflate(R.layout.item, null)
        }
        return o.getView(position, convertView, parent)
    }
}
