//NOT USED NOW
//Add it if we want to parse user input for objects instead of hardcoding them in the code
//or read them from a file


enum Shapes{
    Cube,
    Sphere,
    Plane,
    Cylinder,
}

struct Object {
    shape: Shapes,
    position: (f32, f32, f32),
    color: (u8, u8, u8),
}

impl Object {
    fn new(shape: Shapes, position: (f32, f32, f32), color: (u8, u8, u8)) -> Self {
       //match to shape from input and create object with position and color
       let shape = Shapes::new(shape);
        Object { shape, position, color }
    }
}

impl Shapes {
    fn new(shape: Shapes) -> Self {
        match shape {
            "cube" => Shapes::Cube,
            "sphere" => Shapes::Sphere,
            "plane" => Shapes::Plane,
            "cylinder" => Shapes::Cylinder,
            _ => panic!("Unknown shape type"),
        }
    }
}