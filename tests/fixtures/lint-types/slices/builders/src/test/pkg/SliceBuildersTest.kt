package test.pkg

import android.annotation.SuppressLint
import android.app.PendingIntent
import android.content.Context
import android.graphics.drawable.Icon
import android.net.Uri
import androidx.core.graphics.drawable.IconCompat
import androidx.core.util.Consumer
import androidx.slice.builders.GridRowBuilder
import androidx.slice.builders.ListBuilder
import androidx.slice.builders.SliceAction

class SliceBuildersTest {
    fun emptyListBuilder(ctx: Context, uri: Uri) {
        ListBuilder(ctx, uri, 0L)
    }

    fun missingPrimaryAction(ctx: Context, uri: Uri) {
        val lb = ListBuilder(ctx, uri, 0L)
        lb.addRow(ListBuilder.RowBuilder().setTitle("Hi"))
    }

    fun validListWithRowBuilder(ctx: Context, uri: Uri, action: SliceAction) {
        val lb = ListBuilder(ctx, uri, 0L)
        lb.addRow(
            ListBuilder.RowBuilder()
                .setTitle("Hi")
                .setPrimaryAction(action)
        )
    }

    fun validListWithParentCtor(ctx: Context, uri: Uri, action: SliceAction) {
        val lb = ListBuilder(ctx, uri, 0L)
        ListBuilder.RowBuilder(lb)
            .setTitle("Hi")
            .setPrimaryAction(action)
    }

    fun validListWithConsumer(ctx: Context, uri: Uri, action: SliceAction) {
        val lb = ListBuilder(ctx, uri, 0L)
        lb.addRow(Consumer { row ->
            row.setTitle("Hi")
            row.setPrimaryAction(action)
        })
    }

    fun listMixedToggles(ctx: Context, uri: Uri, pi: PendingIntent, icon: IconCompat) {
        val defaultToggle = SliceAction(pi, icon, "Default", true)
        val customToggle = SliceAction(pi, "Custom", true)
        val lb = ListBuilder(ctx, uri, 0L)
        lb.addRow(ListBuilder.RowBuilder().setTitle("Hi").setPrimaryAction(defaultToggle))
        lb.addAction(defaultToggle)
        lb.addAction(customToggle)
    }

    fun emptyRowBuilder() {
        ListBuilder.RowBuilder()
    }

    fun duplicateTimestamps() {
        val rb = ListBuilder.RowBuilder()
        rb.addEndItem(1000L)
        rb.setTitleItem(2000L)
    }

    fun mixedIconAndActionInRow(icon: IconCompat, action: SliceAction) {
        val rb = ListBuilder.RowBuilder()
        rb.addEndItem(icon, 0)
        rb.addEndItem(action)
    }

    fun mixedActionAndNativeIconInRow(icon: Icon, action: SliceAction) {
        val rb = ListBuilder.RowBuilder()
        rb.addEndItem(action)
        rb.addEndItem(icon, 0)
    }

    fun rowMixedToggles(pi: PendingIntent, icon: IconCompat) {
        val defaultToggle = SliceAction(pi, icon, "Default", true)
        val customToggle = SliceAction(pi, "Custom", true)
        val rb = ListBuilder.RowBuilder()
        rb.addEndItem(defaultToggle)
        rb.addEndItem(customToggle)
    }

    fun emptyHeaderAndCell() {
        ListBuilder.HeaderBuilder()
        GridRowBuilder.CellBuilder()
    }

    fun validHeaderAndCell(icon: IconCompat): ListBuilder.HeaderBuilder {
        val cell = GridRowBuilder.CellBuilder()
        cell.addText("hello")
        val header = ListBuilder.HeaderBuilder()
        return header
    }

    @SuppressLint("Slices")
    fun suppressedEmpty() {
        ListBuilder.RowBuilder()
    }
}
