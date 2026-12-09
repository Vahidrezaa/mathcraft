%% s04 — Aerospace Engineering: 3D flight trajectory with attitude cones
% An aero student plots a looping helicopter flight path from GPS +
% attitude logs: plot3 colored by altitude, 3D quiver segments for
% heading, and a shadow projection on the ground plane.
clear; close all; clc;

t = 0:0.05:10;
% Banked circle climb (helicopter survey pattern)
x = 40*sin(0.5*t);
y = 40*cos(0.5*t);
z = 5 + 2.5*t;                       % climb rate 2.5 m/s

% Simple attitude model: heading along velocity + pitch from climb
vx = 20*cos(0.5*t); vy = -20*sin(0.5*t); vz = 2.5*ones(size(t));

figure('Name','Flight 3D');
plot3(x, y, z, 'b-', 'LineWidth', 1.6);
hold on;
% ground shadow (altitude = 0 plane)
plot3(x, y, 0*z, 'k:', 'LineWidth', 1);
% vertical drop lines every second
for k = 1:5:length(t)
    plot3([x(k) x(k)], [y(k) y(k)], [0 z(k)], 'k-.', 'LineWidth', 0.5);
end
grid on; box on;
xlabel('East [m]'); ylabel('North [m]'); zlabel('Alt [m]');
title('Survey flight path with ground shadow');
legend({'path','shadow','drops'});

% Arrow segments (quiver3 replacement via plot3 of short segments)
figure('Name','Attitude vectors');
plot3(x, y, z, 'Color', [0.6 0.6 0.6]);
hold on;
s = 0.06;   % arrow length scale
for k = 1:12:length(t)
    plot3([x(k) x(k)+s*vx(k)], [y(k) y(k)+s*vy(k)], [z(k) z(k)+s*vz(k)], ...
          'r-', 'LineWidth', 1.2);
end
xlabel('East [m]'); ylabel('North [m]'); zlabel('Alt [m]');
title('Velocity vectors along path');
grid on;

fprintf('flight time %.0f s, max alt %.1f m\n', t(end), max(z));
fprintf('done — 2 figures expected\n');
