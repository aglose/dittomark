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

@Composable
fun SupplementaryOrder(modifier: Modifier = Modifier) {
    𝐀(Modifier.clickable { }.clip(CircleShape))
    Ǆ(Modifier.clickable { }.clip(CircleShape))
    ǅ(Modifier.clickable { }.clip(CircleShape))
}
