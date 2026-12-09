%% s02 — Electrical Engineering: antenna radiation pattern (3D polar)
% A final-year telecom student visualizes a half-wave dipole pattern:
% expected surf on spherical coordinates, 3D polar-style surface,
% dB-scaled color, colorbar, and a mesh variant for the same data.
clear; close all; clc;

theta = linspace(0, pi, 181);   % elevation
phi   = linspace(0, 2*pi, 361); % azimuth
[T, P] = meshgrid(theta, phi);

% Half-wave dipole element pattern
U = abs(cos(pi/2 * cos(T))./sin(T));   % zero at poles
U = U ./ max(U(:));                    % normalize
G = 20*log10(U + 1e-6);               % dB, floor -120
G = max(G, -20);                      % clamp floor at -20 dB for plotting

% Cartesian embedding of the spherical pattern
R = U;
Xs = R .* sin(T) .* cos(P);
Ys = R .* sin(T) .* sin(P);
Zs = R .* cos(T);

figure('Name','Dipole 3D pattern');
surf(Xs, Ys, Zs, G);
xlabel('x [\lambda]'); ylabel('y [\lambda]'); zlabel('z [\lambda]');
title('Half-wave dipole radiation pattern');
colorbar; colormap(jet);
axis equal;
view(45, 30);

figure('Name','Dipole mesh');
mesh(Xs, Ys, Zs, G);
xlabel('x'); ylabel('y'); zlabel('z');
title('Same pattern as wire mesh');
colorbar; colormap(jet);
axis equal;

fprintf('peak gain displayed: %.1f dB\n', max(G(:)));
fprintf('done — 2 figures expected\n');
