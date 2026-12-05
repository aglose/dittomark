package test.pkg

import android.view.View
import android.view.ViewGroup
import androidx.recyclerview.widget.RecyclerView
import androidx.recyclerview.widget.RecyclerView.Adapter

class VH(v: View) : RecyclerView.ViewHolder(v)

class Lambda : RecyclerView.Adapter<VH>() {
    var kept = 0
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: VH, position: Int) {
        holder.itemView.setOnClickListener { println(position) }
    }
}

class Field : RecyclerView.Adapter<VH>() {
    var kept = 0
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: VH, position: Int) {
        kept = position
    }
}

class ThisField : RecyclerView.Adapter<VH>() {
    var kept = 0
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: VH, position: Int) {
        this.kept = position
    }
}

class LocalCopy : RecyclerView.Adapter<VH>() {
    var kept = 0
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: VH, position: Int) {
        val local = position
        kept = local
    }
}

class LocalInObject : RecyclerView.Adapter<VH>() {
    var kept = 0
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: VH, position: Int) {
        val local = position
        holder.itemView.setOnClickListener(object : View.OnClickListener {
            override fun onClick(v: View?) {
                println(local)
            }
        })
    }
}

class HolderPosition : RecyclerView.Adapter<VH>() {
    var kept = 0
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: VH, position: Int) {
        holder.itemView.setOnClickListener(object : View.OnClickListener {
            override fun onClick(v: View?) {
                println(holder.position)
            }
        })
    }
}

class ShadowParam : RecyclerView.Adapter<VH>() {
    var kept = 0
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: VH, position: Int) {
        holder.itemView.setOnClickListener(object : View.OnClickListener {
            override fun onClick(v: View?) {
                fun f(position: Int) = println(position)
            }
        })
    }
}

class InObjectProp : RecyclerView.Adapter<VH>() {
    var kept = 0
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: VH, position: Int) {
        holder.itemView.setOnClickListener(object : View.OnClickListener {
            val saved = position
            override fun onClick(v: View?) {}
        })
    }
}

class AfterObject : RecyclerView.Adapter<VH>() {
    var kept = 0
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: VH, position: Int) {
        holder.itemView.setOnClickListener(object : View.OnClickListener {
            override fun onClick(v: View?) {
                println(1)
            }
        })
        println(position)
    }
}

class LocalClass : RecyclerView.Adapter<VH>() {
    var kept = 0
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: VH, position: Int) {
        class L { fun f() = position }
    }
}

class Runnable : RecyclerView.Adapter<VH>() {
    var kept = 0
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: VH, position: Int) {
        holder.itemView.post(Runnable { println(position) })
    }
}

class RunnableObject : RecyclerView.Adapter<VH>() {
    var kept = 0
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: VH, position: Int) {
        holder.itemView.post(object : Runnable {
            override fun run() { println(position) }
        })
    }
}

class Template : RecyclerView.Adapter<VH>() {
    var kept = 0
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: VH, position: Int) {
        holder.itemView.setOnClickListener(object : View.OnClickListener {
            override fun onClick(v: View?) {
                println("at $position")
            }
        })
    }
}

class NamedArg : RecyclerView.Adapter<VH>() {
    var kept = 0
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: VH, position: Int) {
        holder.itemView.setOnClickListener(object : View.OnClickListener {
            override fun onClick(v: View?) {
                println(maxOf(a = position, b = 1))
            }
        })
    }
}

class Imported : Adapter<VH>() {
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(vh: VH, pos: Int, payloads: MutableList<Any>) {
        vh.itemView.setOnTouchListener(object : View.OnTouchListener {
            override fun onTouch(v: View?, event: android.view.MotionEvent?): Boolean = pos > 0
        })
    }

    override fun onBindViewHolder(holder: VH, position: Int) {}
}

class Suppressed : RecyclerView.Adapter<VH>() {
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    @android.annotation.SuppressLint("RecyclerView")
    override fun onBindViewHolder(holder: VH, position: Int) {
        holder.itemView.setOnClickListener(object : View.OnClickListener {
            override fun onClick(v: View?) {
                println(position)
            }
        })
    }
}

class NotAnAdapter {
    fun onBindViewHolder(holder: VH, position: Int) {
        holder.itemView.setOnClickListener(object : View.OnClickListener {
            override fun onClick(v: View?) {
                println(position)
            }
        })
    }
}
