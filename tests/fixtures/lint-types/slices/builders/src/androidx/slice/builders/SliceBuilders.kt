package androidx.slice.builders

import android.app.PendingIntent
import android.content.Context
import android.graphics.drawable.Icon
import android.net.Uri
import androidx.core.graphics.drawable.IconCompat
import androidx.core.util.Consumer

class SliceAction {
    constructor(action: PendingIntent, icon: IconCompat, title: CharSequence)
    constructor(action: PendingIntent, icon: IconCompat, imageMode: Int, title: CharSequence)
    constructor(action: PendingIntent, title: CharSequence, isChecked: Boolean)
    constructor(action: PendingIntent, icon: IconCompat, title: CharSequence, isChecked: Boolean)
}

class ListBuilder(context: Context, uri: Uri, ttl: Long) {
    fun addRow(builder: RowBuilder): ListBuilder = this
    fun addRow(c: Consumer<RowBuilder>): ListBuilder = this
    fun addHeader(builder: HeaderBuilder): ListBuilder = this
    fun addGridRow(builder: GridRowBuilder): ListBuilder = this
    fun addInputRange(builder: InputRangeBuilder): ListBuilder = this
    fun addRange(builder: RangeBuilder): ListBuilder = this
    fun addAction(action: SliceAction): ListBuilder = this

    class RowBuilder {
        constructor()
        constructor(parent: ListBuilder)
        fun setTitle(title: CharSequence): RowBuilder = this
        fun setSubtitle(subtitle: CharSequence): RowBuilder = this
        fun setPrimaryAction(action: SliceAction): RowBuilder = this
        fun addEndItem(timestamp: Long): RowBuilder = this
        fun addEndItem(action: SliceAction): RowBuilder = this
        fun addEndItem(icon: IconCompat, imageMode: Int): RowBuilder = this
        fun addEndItem(icon: Icon, imageMode: Int): RowBuilder = this
        fun setTitleItem(timestamp: Long): RowBuilder = this
        fun setTitleItem(action: SliceAction): RowBuilder = this
        fun setTitleItem(icon: IconCompat, imageMode: Int): RowBuilder = this
        fun setTitleItem(icon: Icon, imageMode: Int): RowBuilder = this
    }

    class HeaderBuilder {
        constructor()
        constructor(parent: ListBuilder)
        fun setTitle(title: CharSequence): HeaderBuilder = this
        fun setSubtitle(subtitle: CharSequence): HeaderBuilder = this
        fun setSummary(summary: CharSequence): HeaderBuilder = this
        fun setSummarySubtitle(summary: CharSequence): HeaderBuilder = this
        fun setPrimaryAction(action: SliceAction): HeaderBuilder = this
    }

    class InputRangeBuilder {
        constructor()
        constructor(parent: ListBuilder)
        fun setPrimaryAction(action: SliceAction): InputRangeBuilder = this
    }

    class RangeBuilder {
        constructor()
        constructor(parent: ListBuilder)
        fun setPrimaryAction(action: SliceAction): RangeBuilder = this
    }
}

class GridRowBuilder {
    constructor()
    constructor(parent: ListBuilder)
    fun addCell(builder: CellBuilder): GridRowBuilder = this
    fun setPrimaryAction(action: SliceAction): GridRowBuilder = this

    class CellBuilder {
        constructor()
        constructor(parent: GridRowBuilder)
        fun addText(text: CharSequence): CellBuilder = this
        fun addTitleText(text: CharSequence): CellBuilder = this
        fun addImage(icon: IconCompat, imageMode: Int): CellBuilder = this
    }
}
