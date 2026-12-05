package c54

sealed class MySerializable : java.io.Serializable {
    data class FirstType(val first: String) : MySerializable()
    data class SecondType(val second: Int) : MySerializable()
}
