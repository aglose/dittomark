package app.pkg

import android.content.Context
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup

fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
    val a = LayoutInflater.from(parent!!.context).inflate(R.layout.item, null) ?: convertView
    return a
}

class Local(val inflater: LayoutInflater) {
    fun outer() {
        fun getView(position: Int, convertView: View?, parent: ViewGroup?): View = inflater.inflate(R.layout.item, null)
    }
    fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
        return inflater?.inflate(R.layout.item, null)!!
    }
}

class Chain(val inflater: LayoutInflater) {
    fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
        return inflater.inflate(R.layout.item, null).also { it.tag = 1 }
    }
}

class ConditionOnly(val inflater: LayoutInflater) {
    fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
        val a = inflater.inflate(R.layout.item, null)
        if (inflater.inflate(R.layout.item, null) == null) return a
        return a
    }
}
