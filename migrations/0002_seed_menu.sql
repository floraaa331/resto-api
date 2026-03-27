-- Seed 20 realistic menu items across multiple categories
INSERT INTO menu_items (name, description, price, category, is_available, preparation_time_minutes, image_url) VALUES

-- Burgers
('Classic Smash Burger',
 'Double smashed patty, American cheese, pickles, special sauce, brioche bun',
 12.90, 'burgers', true, 12, 'https://images.unsplash.com/photo-1568901346375-23c9450c58cd?w=400'),

('Mushroom Swiss Burger',
 'Beef patty, sautéed mushrooms, Swiss cheese, truffle mayo, brioche bun',
 14.50, 'burgers', true, 15, 'https://images.unsplash.com/photo-1553979459-d2229ba7433b?w=400'),

('Crispy Chicken Burger',
 'Fried chicken thigh, coleslaw, pickled jalapeños, honey mustard, potato bun',
 13.90, 'burgers', true, 18, 'https://images.unsplash.com/photo-1606755962773-d324e0a13086?w=400'),

-- Pizza
('Margherita DOC',
 'San Marzano tomatoes, fior di latte mozzarella, fresh basil, extra virgin olive oil',
 13.00, 'pizza', true, 20, 'https://images.unsplash.com/photo-1574071318508-1cdbab80d002?w=400'),

('Diavola',
 'Spicy Calabrian salami, mozzarella, tomato sauce, chilli oil',
 15.50, 'pizza', true, 22, 'https://images.unsplash.com/photo-1628840042765-356cda07504e?w=400'),

('Prosciutto e Rucola',
 'Prosciutto di Parma, rocket, Grana Padano, cherry tomatoes, mozzarella',
 17.00, 'pizza', true, 22, 'https://images.unsplash.com/photo-1565299624946-b28f40a0ae38?w=400'),

('Quattro Formaggi',
 'Mozzarella, gorgonzola, fontina, Grana Padano, walnuts, honey drizzle',
 16.00, 'pizza', true, 20, NULL),

-- Pasta
('Spaghetti Carbonara',
 'Guanciale, egg yolk, Pecorino Romano, black pepper — classic Roman style',
 14.00, 'pasta', true, 15, 'https://images.unsplash.com/photo-1612874742237-6526221588e3?w=400'),

('Pappardelle al Ragù',
 'Slow-braised beef and pork ragù, fresh pappardelle, Parmigiano',
 16.50, 'pasta', true, 20, NULL),

('Cacio e Pepe',
 'Fresh tonnarelli, Pecorino Romano, Parmigiano, tellicherry black pepper',
 13.50, 'pasta', true, 15, NULL),

-- Salads & Starters
('Burrata & Heirloom Tomatoes',
 'Creamy burrata, heirloom tomatoes, basil oil, sea salt, toasted sourdough',
 11.00, 'starters', true, 5, 'https://images.unsplash.com/photo-1592417817098-8fd3d9eb14a5?w=400'),

('Caesar Salad',
 'Romaine hearts, house Caesar dressing, croutons, anchovies, Parmigiano',
 10.50, 'salads', true, 8, NULL),

('Beef Tartare',
 'Hand-chopped beef fillet, capers, cornichons, shallots, Dijon, quail egg',
 16.00, 'starters', true, 10, NULL),

-- Sides
('Truffle Fries',
 'Crispy fries, truffle oil, Parmigiano, fresh parsley',
 6.50, 'sides', true, 8, NULL),

('Seasonal Vegetables',
 'Charred broccolini, roasted peppers, garlic, lemon',
 5.50, 'sides', true, 10, NULL),

-- Desserts
('Tiramisu',
 'Mascarpone cream, savoiardi, espresso, cocoa powder — classic recipe',
 7.50, 'desserts', true, 5, 'https://images.unsplash.com/photo-1571877227200-a0d98ea607e9?w=400'),

('Crème Brûlée',
 'Vanilla bean custard with caramelised sugar crust',
 7.00, 'desserts', true, 5, NULL),

-- Drinks
('San Pellegrino 750ml',
 'Sparkling mineral water',
 3.50, 'drinks', true, 1, NULL),

('Fresh Orange Juice',
 'Cold-pressed seasonal oranges',
 4.50, 'drinks', true, 3, NULL),

('Espresso',
 'Single origin Colombian blend, double shot',
 2.80, 'drinks', true, 3, NULL)

ON CONFLICT DO NOTHING;
