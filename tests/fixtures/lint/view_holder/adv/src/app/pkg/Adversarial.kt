package app.pkg

import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup

typealias V = View

class Internal(val inflater: LayoutInflater) {
    internal fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
        return inflater.inflate(R.layout.item, null)
    }
}

class Ctx

class Contextual(val inflater: LayoutInflater) {
    context(c: Ctx)
    fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
        return inflater.inflate(R.layout.item, null)
    }
}


class Renamed(val inflater: LayoutInflater) {
    @JvmName("other")
    fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
        return inflater.inflate(R.layout.item, null)
    }
}

class Defaults(val inflater: LayoutInflater) {
    fun getView(position: Int, convertView: View? = null, parent: ViewGroup? = null): View {
        return inflater.inflate(R.layout.item, null)
    }
}

class Backticks(val inflater: LayoutInflater) {
    fun `getView`(position: Int, convertView: View?, parent: ViewGroup?): View {
        return inflater.`inflate`(R.layout.item, null)
    }
}

class TryCatch(val inflater: LayoutInflater) {
    fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
        return try { inflater.inflate(R.layout.item, null) } catch (e: Exception) { throw e }
    }
}

class SafeChain(val inflater: LayoutInflater?) {
    fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
        val a = inflater?.inflate(R.layout.item, null)
        val b = (inflater)!!.inflate(R.layout.item, null)
        val c = inflater.let { it!!.inflate(R.layout.item, null) }
        return a!!
    }
}

class AndOr(val inflater: LayoutInflater) {
    fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
        val ok = convertView == null && inflater.inflate(R.layout.item, null) != null
        return convertView!!
    }
}

class InLocalFun(val inflater: LayoutInflater) {
    fun getView(position: Int, convertView: View?, parent: ViewGroup?): View {
        fun make() = inflater.inflate(R.layout.item, null)
        return make()
    }
}

class Unconditional2 {
    fun getView(position: Int, convertView: View?, parent: ViewGroup?, vararg x: Int): View? = null
    @Suppress("ViewHolder")
    fun getView(position: Int, convertView: View?, parent: ViewGroup): View = LayoutInflater.from(null).inflate(0, null)
}

class Java(val inflater: LayoutInflater) {
    fun getView(position: java.lang.Integer, convertView: View?, parent: ViewGroup?): View = inflater.inflate(0, null)
    fun getView(position: kotlin.Int, convertView: View, parent: ViewGroup): View = inflater.inflate(0, null)
}

internal fun getView(position: Int, convertView: View?, parent: ViewGroup?): View = LayoutInflater.from(null).inflate(0, null)
