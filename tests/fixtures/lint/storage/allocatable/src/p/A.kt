package p

import android.os.storage.StorageManager
import java.io.File
import java.util.UUID

fun f(file: File, sm: StorageManager, uuid: UUID) {
    if (file.usableSpace > 0) {
        sm.getAllocatableBytes(uuid)
    }
}
