package test.pkg

import androidx.recyclerview.widget.DiffUtil

open class EdgeItem(val id: Int)
data class EdgeData(val id: Int) : EdgeItem(id)
sealed class EdgeSealed {
    class S1(val id: Int) : EdgeSealed()
}
object SingletonObj

class EdgeDiffCallback : DiffUtil.ItemCallback<EdgeItem>() {
    override fun areItemsTheSame(oldItem: EdgeItem, newItem: EdgeItem) = oldItem.id == newItem.id

    // Wrong parameter count overloads (must not report):
    fun areContentsTheSame(oldItem: EdgeItem): Boolean = oldItem == oldItem
    fun areContentsTheSame(a: EdgeItem, b: EdgeItem, extra: Int): Boolean = a == b && extra > 0

    override fun areContentsTheSame(oldItem: EdgeItem, newItem: EdgeItem): Boolean {
        // Parenthesized expression:
        val p = (oldItem == newItem)
        // Negated `!is` must NOT suppress:
        if (oldItem !is EdgeData) {
            if (oldItem == newItem) return true
        }
        // Cast on DIFFERENT variable (`newItem` instead of `oldItem`) must NOT suppress:
        if (newItem is EdgeData) {
            if (oldItem == newItem) return true
        }
        // Inside lambda:
        val inLambda = listOf(1).all { oldItem == newItem }
        // Positive cast with &&:
        val guarded = oldItem is EdgeData && (oldItem == newItem)
        return p && inLambda && guarded
    }
}

class SealedEqualsCallCallback : DiffUtil.ItemCallback<EdgeSealed>() {
    override fun areItemsTheSame(oldItem: EdgeSealed, newItem: EdgeSealed) = true
    override fun areContentsTheSame(oldItem: EdgeSealed, newItem: EdgeSealed): Boolean {
        // `==` on sealed is OK, `.equals()` resolves to java.lang.Object.equals:
        val ok = oldItem == newItem
        val callEq = oldItem.equals(newItem)
        return ok && callEq
    }
}

class ObjectSingletonCallback : DiffUtil.ItemCallback<SingletonObj>() {
    override fun areItemsTheSame(oldItem: SingletonObj, newItem: SingletonObj) = true
    override fun areContentsTheSame(oldItem: SingletonObj, newItem: SingletonObj) = oldItem == newItem
}
