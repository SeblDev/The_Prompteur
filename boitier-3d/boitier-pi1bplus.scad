// Boîtier extra-plat pour Raspberry Pi 1 Model B+ — projet Prompteur
// Unités : mm. Origine de la carte = coin bas-gauche du PCB (côté carte SD / micro-USB).
// part = "base" | "couvercle" | "assemblage" | "eclate"
part = "assemblage";

$fn = 48;
// --- Carte Pi 1 B+ (dessin mécanique officiel) ---
PCB_L = 85; PCB_W = 56; PCB_T = 1.4; PCB_R = 3;
HOLES = [[3.5,3.5],[61.5,3.5],[3.5,52.5],[61.5,52.5]];

// --- Boîtier ---
WALL   = 2.0;   // épaisseur des parois
FLOOR  = 2.0;   // épaisseur du fond
GAP    = 1.0;   // jeu autour de la carte
STAND  = 3.0;   // hauteur des entretoises (dessous de carte)
TOP_CL = 16.6;  // hauteur au-dessus du PCB (USB double = 16 mm)
LID    = 2.0;   // épaisseur du couvercle
LIP    = 2.5;   // hauteur de la lèvre du couvercle
FIT    = 0.25;  // jeu de la lèvre (augmenter si trop serré)

IN_L = PCB_L + 2*GAP;  IN_W = PCB_W + 2*GAP;
OUT_L = IN_L + 2*WALL; OUT_W = IN_W + 2*WALL;
PCB_Z = FLOOR + STAND;            // dessous du PCB
TOP_Z = PCB_Z + PCB_T;            // dessus du PCB
BOX_H = TOP_Z + TOP_CL;           // hauteur de la base
BX = WALL + GAP; BY = WALL + GAP; // décalage carte -> boîtier

// Connecteur GPIO 2x20 : centré x=32.5, y=52.5
GPIO_X = 32.5; GPIO_Y = 52.5;
// Passage de câble du pédalier (broches 9 à 18) dans la paroi arrière
CABLE_X = 23.5; CABLE_W = 10; CABLE_H = 7;

module rbox(l, w, h, r) {
  hull() for (x=[r, l-r], y=[r, w-r]) translate([x,y,0]) cylinder(r=r, h=h);
}

// Ouvertures, en coordonnées carte (x,y) et hauteur au-dessus du dessus du PCB
module port_cuts() {
  // Côté avant (y = 0) : micro-USB, HDMI, jack audio
  translate([BX+10.6-6, -1, TOP_Z-1.5]) cube([12, WALL+2, 7]);     // micro-USB (fiche surmoulée)
  translate([BX+32-11,  -1, TOP_Z-1.5]) cube([22, WALL+2, 11]);    // HDMI (fiche surmoulée)
  translate([BX+53.5, WALL+1, TOP_Z+3.2]) rotate([90,0,0]) cylinder(d=8, h=WALL+2); // jack 3,5
  // Côté droit (x = 85) : Ethernet + 2 doubles USB
  translate([OUT_L-WALL-1, BY+10.25-8.5, TOP_Z-0.5]) cube([WALL+2, 17, 14.8]); // Ethernet
  for (yc=[29, 47])
    translate([OUT_L-WALL-1, BY+yc-8, TOP_Z-0.5]) cube([WALL+2, 16, TOP_CL+1]); // USB
  // Côté gauche (x = 0) : carte microSD sous le PCB + encoche pour le doigt
  translate([-1, BY+28-8, FLOOR]) cube([WALL+2, 16, STAND+0.01]);
  translate([-1, BY+28-8, FLOOR+0.01]) cube([WALL+2, 16, STAND]);
  translate([WALL/2, BY+28, FLOOR+STAND/2]) scale([1,1,0.6]) sphere(d=12);
  // Fenêtre des LED (PWR/ACT, coin gauche côté GPIO)
  translate([-1, BY+40, TOP_Z+0.5]) cube([WALL+2, 10, 3]);
  // Passage de câble du pédalier dans la paroi arrière (y = max)
  translate([BX+CABLE_X-CABLE_W/2, OUT_W-WALL-1, BOX_H-CABLE_H]) cube([CABLE_W, WALL+2, CABLE_H+1]);
}

module base() {
  difference() {
    rbox(OUT_L, OUT_W, BOX_H, 3);
    translate([WALL, WALL, FLOOR]) rbox(IN_L, IN_W, BOX_H, 1.5);
    port_cuts();
    // aération du fond
    for (i=[0:5]) translate([BX+22+i*5, BY+14, -1]) rbox(2.5, 28, FLOOR+2, 1.2);
  }
  // entretoises (vis M2.5 x 6 autotaraudeuses, avant-trou 2,2 mm)
  for (h=HOLES) translate([BX+h[0], BY+h[1], 0.01]) difference() {
    cylinder(d=6, h=PCB_Z-0.01);
    translate([0,0,FLOOR-0.5]) cylinder(d=2.2, h=STAND+1);
  }
}

module lid() {
  difference() {
    union() {
      rbox(OUT_L, OUT_W, LID, 3);
      // lèvre qui rentre dans la base
      translate([WALL+FIT, WALL+FIT, -LIP]) difference() {
        rbox(IN_L-2*FIT, IN_W-2*FIT, LIP+0.01, 1.3);
        translate([1.6, 1.6, -1]) rbox(IN_L-2*FIT-3.2, IN_W-2*FIT-3.2, LIP+2, 0.5);
      }
    }
    // Ouverture GPIO : laisse passer une nappe IDC 40 broches ou des fils Dupont
    translate([BX+GPIO_X-28, BY+GPIO_Y-5, -LIP-1]) rbox(56, 9.5, LID+LIP+2, 1);
    // Lèvre retirée au droit du passage de câble et des fiches USB/Ethernet
    translate([BX+CABLE_X-CABLE_W/2-0.5, OUT_W-WALL-2, -LIP-1]) cube([CABLE_W+1, WALL+2, LIP+1]);
    translate([OUT_L-WALL-2, WALL, -LIP-1]) cube([WALL+2, IN_W, LIP+1]);
    // aération au-dessus du processeur
    for (i=[0:6]) translate([BX+24+i*5, BY+12, -LIP-1]) rbox(2.5, 26, LID+LIP+2, 1.2);
    // gravure
    translate([OUT_L-6, 6, LID-0.6]) linear_extrude(1)
      text("PROMPTEUR", size=5, halign="right", font="Liberation Sans:style=Bold");
  }
}

// Carte fantôme pour l'aperçu
module pi_ghost() {
  translate([BX, BY, PCB_Z]) {
    color("green") difference() {
      rbox(PCB_L, PCB_W, PCB_T, PCB_R);
      for (h=HOLES) translate([h[0],h[1],-1]) cylinder(d=2.75, h=3);
    }
    translate([0,0,PCB_T]) {
      color("silver") translate([85-21+2.5, 10.25-8, 0]) cube([21, 16, 13.5]);   // Ethernet
      color("silver") for (yc=[29,47]) translate([85-17+2.5, yc-7.5, 0]) cube([17, 15, 16]); // USB
      color("silver") translate([32-7.5, -1, 0]) cube([15, 11.5, 6.2]);   // HDMI
      color("silver") translate([10.6-4, -1, 0]) cube([8, 5.5, 3]);       // micro-USB
      color("black") translate([53.5-3.5, -1, 0]) cube([7, 12, 6]);       // jack
      color("black") translate([GPIO_X-25.4, GPIO_Y-2.54, 0]) cube([50.8, 5.08, 8.5]); // GPIO
      color("dimgray") translate([31-6, 32-6, 0]) cube([12, 12, 1.2]);    // SoC
    }
    color("dimgray") translate([-2.5, 28-6, -1.5]) cube([15, 12, 1.2]);   // microSD
  }
}

if (part == "base") base();
else if (part == "couvercle") rotate([180,0,0]) lid();   // retourné pour l impression : face gravée sur le plateau, lèvre vers le haut
else if (part == "assemblage") { color("SteelBlue") base(); pi_ghost(); %translate([0,0,BOX_H]) lid(); }
else if (part == "eclate") {
  color("SteelBlue") base(); pi_ghost();
  color("LightSteelBlue", 0.9) translate([0,0,BOX_H+30]) lid();
}
