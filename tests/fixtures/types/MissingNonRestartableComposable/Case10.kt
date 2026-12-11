package case10

import androidx.compose.runtime.Composable

class Host
class Holder(val host: Host)

@Composable
fun Host.Content(value: String) {}

@Composable
fun ForwardedReceiver(host: Host, value: String) = host.Content(value)

@Composable
fun PropertyReceiver(holder: Holder, value: String) = holder.host.Content(value)
