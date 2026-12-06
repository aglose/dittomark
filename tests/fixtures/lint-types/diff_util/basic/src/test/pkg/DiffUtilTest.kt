package test.pkg

import android.annotation.SuppressLint
import androidx.recyclerview.widget.DiffUtil

open class PlainItem(val id: Int)

class PlainSub(id: Int) : PlainItem(id)

data class DataItem(val id: Int, val name: String)

sealed class SealedItem {
    class A(val id: Int) : SealedItem()
    class B(val id: Int) : SealedItem()
}

sealed interface SealedIface {
    class Impl(val id: Int) : SealedIface
}

interface PlainIface {
    val id: Int
}

enum class ColorEnum { RED, BLUE }

open class WithEquals(val id: Int) {
    override fun equals(other: Any?): Boolean = other is WithEquals && other.id == id
    override fun hashCode(): Int = id
}

class ChildOfWithEquals(id: Int) : WithEquals(id)

class WrongEquals(val id: Int) {
    fun equals(other: WrongEquals): Boolean = other.id == id
}

class GenericBox<T>(val v: T)

class BadPlainCallback : DiffUtil.ItemCallback<PlainItem>() {
    override fun areItemsTheSame(oldItem: PlainItem, newItem: PlainItem): Boolean {
        return oldItem === newItem
    }

    override fun areContentsTheSame(oldItem: PlainItem, newItem: PlainItem): Boolean {
        val a = oldItem == newItem
        val b = oldItem.equals(newItem)
        val c = oldItem === newItem
        val d = oldItem != newItem
        val e = oldItem !== newItem
        val f = oldItem.id == newItem.id
        val g = oldItem.id === newItem.id
        val h = oldItem === null
        val s = oldItem.toString()
        val hc = oldItem.hashCode()
        return a && b && c && d && e && f && g && h && s.isNotEmpty() && hc != 0
    }
}

val anonCallback = object : DiffUtil.ItemCallback<PlainItem>() {
    override fun areItemsTheSame(oldItem: PlainItem, newItem: PlainItem) = oldItem.id == newItem.id
    override fun areContentsTheSame(oldItem: PlainItem, newItem: PlainItem) = oldItem == newItem
}

object ObjectCallback : DiffUtil.ItemCallback<PlainItem>() {
    override fun areItemsTheSame(oldItem: PlainItem, newItem: PlainItem) = oldItem.id == newItem.id
    override fun areContentsTheSame(oldItem: PlainItem, newItem: PlainItem) = oldItem.equals(newItem)
}

abstract class BaseDiff<T : Any> : DiffUtil.ItemCallback<T>()

class SubDiff : BaseDiff<PlainItem>() {
    override fun areItemsTheSame(oldItem: PlainItem, newItem: PlainItem) = oldItem.id == newItem.id
    override fun areContentsTheSame(oldItem: PlainItem, newItem: PlainItem) = oldItem == newItem
}

class DataCallback : DiffUtil.ItemCallback<DataItem>() {
    override fun areItemsTheSame(oldItem: DataItem, newItem: DataItem) = oldItem.id == newItem.id
    override fun areContentsTheSame(oldItem: DataItem, newItem: DataItem): Boolean {
        val ok1 = oldItem == newItem
        val ok2 = oldItem.equals(newItem)
        val bad = oldItem === newItem
        return ok1 && ok2 && bad
    }
}

class SealedCallback : DiffUtil.ItemCallback<SealedItem>() {
    override fun areItemsTheSame(oldItem: SealedItem, newItem: SealedItem) = oldItem === newItem
    override fun areContentsTheSame(oldItem: SealedItem, newItem: SealedItem): Boolean {
        val ok = oldItem == newItem
        val bad = oldItem === newItem
        return ok && bad
    }
}

class SealedIfaceCallback : DiffUtil.ItemCallback<SealedIface>() {
    override fun areItemsTheSame(oldItem: SealedIface, newItem: SealedIface) = true
    override fun areContentsTheSame(oldItem: SealedIface, newItem: SealedIface) = oldItem == newItem
}

class PlainIfaceCallback : DiffUtil.ItemCallback<PlainIface>() {
    override fun areItemsTheSame(oldItem: PlainIface, newItem: PlainIface) = oldItem.id == newItem.id
    override fun areContentsTheSame(oldItem: PlainIface, newItem: PlainIface) = oldItem == newItem
}

class EnumCallback : DiffUtil.ItemCallback<ColorEnum>() {
    override fun areItemsTheSame(oldItem: ColorEnum, newItem: ColorEnum) = oldItem == newItem
    override fun areContentsTheSame(oldItem: ColorEnum, newItem: ColorEnum) = oldItem == newItem && oldItem.equals(newItem)
}

class WithEqualsCallback : DiffUtil.ItemCallback<ChildOfWithEquals>() {
    override fun areItemsTheSame(oldItem: ChildOfWithEquals, newItem: ChildOfWithEquals) = oldItem.id == newItem.id
    override fun areContentsTheSame(oldItem: ChildOfWithEquals, newItem: ChildOfWithEquals) = oldItem == newItem && oldItem.equals(newItem)
}

class WrongEqualsCallback : DiffUtil.ItemCallback<WrongEquals>() {
    override fun areItemsTheSame(oldItem: WrongEquals, newItem: WrongEquals) = oldItem.id == newItem.id
    override fun areContentsTheSame(oldItem: WrongEquals, newItem: WrongEquals) = oldItem == newItem
}

class GenericCallback : DiffUtil.ItemCallback<GenericBox<String>>() {
    override fun areItemsTheSame(oldItem: GenericBox<String>, newItem: GenericBox<String>) = oldItem.v == newItem.v
    override fun areContentsTheSame(oldItem: GenericBox<String>, newItem: GenericBox<String>): Boolean {
        val a = oldItem == newItem
        val b = oldItem.equals(newItem)
        return a && b
    }
}

class CastGuardCallback : DiffUtil.ItemCallback<Any>() {
    override fun areItemsTheSame(oldItem: Any, newItem: Any) = true
    override fun areContentsTheSame(oldItem: Any, newItem: Any): Boolean {
        if (oldItem is DataItem && oldItem == newItem) return true
        if (oldItem is DataItem) {
            return oldItem == newItem
        }
        if (oldItem is WithEquals && oldItem.equals(newItem)) return true
        if (oldItem is PlainItem) {
            return oldItem == newItem
        }
        return oldItem == newItem
    }
}

class SuppressedCallback : DiffUtil.ItemCallback<PlainItem>() {
    override fun areItemsTheSame(oldItem: PlainItem, newItem: PlainItem) = oldItem.id == newItem.id

    @SuppressLint("DiffUtilEquals")
    override fun areContentsTheSame(oldItem: PlainItem, newItem: PlainItem): Boolean {
        return oldItem == newItem
    }
}

class NotADiffUtil {
    fun areContentsTheSame(oldItem: PlainItem, newItem: PlainItem): Boolean {
        return oldItem == newItem || oldItem === newItem
    }
}
