package p

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun Supplementary(modifier: Modifier = Modifier) {
    Column {
        𝐀(modifier = modifier.clip(CircleShape).clickable { })
        Ǆ(modifier = modifier.clip(CircleShape).clickable { })
        ǅ(modifier = Modifier.clip(CircleShape).clickable { })
        ᾈ(modifier = modifier)
    }
}

@Composable
fun SupplementaryReuse(modifier: Modifier = Modifier) {
    Box {
        𝐀(modifier)
        𝐁(modifier)
    }
}
