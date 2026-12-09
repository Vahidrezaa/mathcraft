%% s03 — Civil Engineering: terrain cut/fill + excavation contour map
% A civil student with a topography lab builds a dig site: expected
% surface from grid elevation data, contour + contourf map, filled
% cutting volume estimation, and shading variants.
clear; close all; clc;

% Synthetic but realistic construction site 60m x 40m, 5m grid
[X, Y] = meshgrid(0:5:60, 0:5:40);
Z = 2 + 0.02*X + 0.015*Y + 1.5*sin(X/9).*cos(Y/7);   % elevation [m]

figure('Name','Site terrain');
surf(X, Y, Z, 'EdgeColor','none');
xlabel('Easting [m]'); ylabel('Northing [m]'); zlabel('Elevation [m]');
title('Construction site terrain');
colormap(parula); colorbar;
view(135, 40);

% Design grade plane and cut/fill
Zdesign = 3.0 * ones(size(Z));      % target platform elevation
cut  = max(Z - Zdesign, 0);        % soil to remove
fill = max(Zdesign - Z, 0);        % soil to add
dA   = 5 * 5;                      % cell area
fprintf('cut  volume = %.1f m^3\n', sum(cut(:))*dA);
fprintf('fill volume = %.1f m^3\n', sum(fill(:))*dA);

figure('Name','Cut/fill map');
contourf(X, Y, cut - fill, 20);
colorbar; colormap(jet);
xlabel('Easting [m]'); ylabel('Northing [m]');
title('Cut (+) / Fill (-) depth map');
axis equal;

figure('Name','Contour lines');
contour(X, Y, Z, 12);
xlabel('Easting [m]'); ylabel('Northing [m]');
title('Elevation contours (0.5 m steps feel)'); grid on;
axis equal;

fprintf('done — 3 figures expected\n');
