package test.pkg

import android.view.View
import android.view.ViewGroup
import androidx.recyclerview.widget.RecyclerView

// Real lint reports both; greenlight does not follow a name declared again or a `var` copy.
class ShadowProp : RecyclerView.Adapter<VH>() {
    var kept = 0
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: VH, position: Int) {
        holder.itemView.setOnClickListener(object : View.OnClickListener {
            val position = 1
            override fun onClick(v: View?) {
                println(position)
            }
        })
    }
}

class VarInit : RecyclerView.Adapter<VH>() {
    var kept = 0
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH = VH(parent)
    override fun getItemCount(): Int = 0

    override fun onBindViewHolder(holder: VH, position: Int) {
        var copy = 0
        copy = position
        holder.itemView.setOnClickListener(object : View.OnClickListener {
            override fun onClick(v: View?) {
                println(copy)
            }
        })
    }
}

