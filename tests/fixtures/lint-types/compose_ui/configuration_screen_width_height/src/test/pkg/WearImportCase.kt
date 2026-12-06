package test.pkg

import android.content.res.Configuration
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalConfiguration
import androidx.wear.compose.FakeWearMarker

@Composable
fun WearImportSkipped(cfg: Configuration) {
    val w = LocalConfiguration.current.screenWidthDp
    val h = cfg.screenHeightDp
}
