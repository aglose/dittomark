package test

import android.annotation.SuppressLint
import android.view.View
import android.view.ViewGroup
import androidx.recyclerview.widget.RecyclerView

class MyBinder {
    fun setTitle(s: String) {}
    fun setSubtitle(s: String) {}
    fun executePendingBindings() {}
}

class GoodHolder(v: View) : RecyclerView.ViewHolder(v) {
    @JvmField val dataBinder: MyBinder = MyBinder()
}

class PlainHolder(v: View, val dataBinder: MyBinder) : RecyclerView.ViewHolder(v)
class CtorJvmHolder(v: View, @JvmField val dataBinder: MyBinder) : RecyclerView.ViewHolder(v)
class LateinitHolder(v: View) : RecyclerView.ViewHolder(v) {
    lateinit var dataBinder: MyBinder
}

abstract class BaseAdapter<VH : RecyclerView.ViewHolder> : RecyclerView.Adapter<VH>() {
    override fun getItemCount(): Int = 0
}

class PositiveAdapter : RecyclerView.Adapter<GoodHolder>() {
    @JvmField val dataBinder: MyBinder = MyBinder()

    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): GoodHolder = GoodHolder(View(parent.context))
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: GoodHolder, position: Int) {
        // Multiple calls in same block: only last call reported
        holder.dataBinder.setTitle("a")
        holder.dataBinder.setSubtitle("b")
    }

    override fun onBindViewHolder(holder: GoodHolder, position: Int, payloads: MutableList<Any>) {
        // 3-arg overload + unqualified field
        dataBinder.setTitle("c")
    }
}

class BranchingAdapter : BaseAdapter<GoodHolder>() {
    @JvmField val dataBinder: MyBinder = MyBinder()

    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): GoodHolder = GoodHolder(View(parent.context))

    override fun onBindViewHolder(holder: GoodHolder, position: Int) {
        // executePendingBindings in else is NOT reachable from then
        if (position == 0) {
            holder.dataBinder.setTitle("then")
        } else {
            holder.dataBinder.executePendingBindings()
        }
        // Different field: this.dataBinder vs holder.dataBinder
        if (position == 1) {
            this.dataBinder.setTitle("own")
            holder.dataBinder.executePendingBindings()
        }
        // Early return before executePendingBindings
        if (position == 2) {
            holder.dataBinder.setTitle("early")
            return
        }
        // when branches do not fall through in Kotlin
        when (position) {
            3 -> holder.dataBinder.setTitle("w3")
            4 -> holder.dataBinder.executePendingBindings()
        }
    }
}

class NegativeAdapter : RecyclerView.Adapter<GoodHolder>() {
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): GoodHolder = GoodHolder(View(parent.context))
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: GoodHolder, position: Int) {
        if (position == 0) {
            holder.dataBinder.setTitle("ok-branch")
        }
        holder.dataBinder.setSubtitle("ok")
        holder.dataBinder.executePendingBindings()
    }
}

class LoopAdapter : RecyclerView.Adapter<GoodHolder>() {
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): GoodHolder = GoodHolder(View(parent.context))
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: GoodHolder, position: Int) {
        for (i in 0..1) {
            holder.dataBinder.executePendingBindings()
            holder.dataBinder.setTitle("loop")
        }
    }
}

class NonFieldAdapter : RecyclerView.Adapter<PlainHolder>() {
    val dataBinder: MyBinder = MyBinder()
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): PlainHolder = PlainHolder(View(parent.context), MyBinder())
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: PlainHolder, position: Int) {
        holder.dataBinder.setTitle("plain")
        dataBinder.setTitle("plain-self")
        val local = GoodHolder(holder.itemView)
        val ctorH = CtorJvmHolder(holder.itemView, MyBinder())
        ctorH.dataBinder.setTitle("ctor-jvm")
        val lateH = LateinitHolder(holder.itemView)
        lateH.dataBinder.setTitle("lateinit")
        val dataBinder = MyBinder()
        dataBinder.setTitle("local-var")
    }
}

class NotAnAdapter {
    fun onBindViewHolder(holder: GoodHolder, position: Int) {
        holder.dataBinder.setTitle("not-adapter")
    }
}

class SuppressedAdapter : RecyclerView.Adapter<GoodHolder>() {
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): GoodHolder = GoodHolder(View(parent.context))
    override fun getItemCount(): Int = 0

    @SuppressLint("PendingBindings")
    override fun onBindViewHolder(holder: GoodHolder, position: Int) {
        holder.dataBinder.setTitle("suppressed")
    }
}
