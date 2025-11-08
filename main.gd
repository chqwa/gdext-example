extends Node2D


func _ready() -> void:
	var c = Calculator.new()
	print_debug(c.add(17, 25))
	print_debug(c.sub(17, 25))


