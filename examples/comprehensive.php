<?php

// Variables
$name = "Phoenix";
$age = 25;
$is_active = true;

// Arrays
$numbers = [1, 2, 3, 4, 5];
$assoc = ["name" => "John", "age" => 30];

// Functions
function greet($name) {
    return "Hello, " . $name . "!";
}

function add($a, $b) {
    return $a + $b;
}

// Classes
class Person {
    public $name;
    public $age;

    public function __construct($name, $age) {
        $this->name = $name;
        $this->age = $age;
    }

    public function introduce() {
        echo "Hi, I'm " . $this->name . " and I'm " . $this->age . " years old.\n";
    }
}

// Loops
function test_loops() {
    // For loop
    for ($i = 0; $i < 5; $i++) {
        echo "For loop: " . $i . "\n";
    }

    // Foreach loop
    foreach ($numbers as $num) {
        echo "Foreach: " . $num . "\n";
    }

    foreach ($assoc as $key => $value) {
        echo "Assoc: " . $key . " => " . $value . "\n";
    }

    // While loop
    $count = 0;
    while ($count < 3) {
        echo "While: " . $count . "\n";
        $count++;
    }
}

// Conditionals
function test_conditionals($value) {
    if ($value > 10) {
        echo "Value is greater than 10\n";
    } elseif ($value > 5) {
        echo "Value is greater than 5\n";
    } else {
        echo "Value is 5 or less\n";
    }
}

// Main function
function main() {
    echo greet($name) . "\n";
    echo "Sum: " . add(5, 3) . "\n";

    $person = new Person("Alice", 28);
    $person->introduce();

    test_loops();
    test_conditionals(7);
    test_conditionals(12);
    test_conditionals(3);

    // Echo statements
    echo "This is a test of PHP features in Phoenix Engine\n";
    echo "Name: ", $name, ", Age: ", $age, "\n";
}

main();