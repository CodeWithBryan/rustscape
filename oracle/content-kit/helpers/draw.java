 /** RandomFunction.RANDOM.nextInt: the next of the case's "draws" (0 once they are used up). */
 public static int draw(){kitState();List d=(List)world.getOrDefault("draws",Collections.emptyList());return drawn<d.size()?Rec.n(d.get(drawn++)):0;}
