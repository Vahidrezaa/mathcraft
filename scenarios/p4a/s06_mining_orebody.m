%% s06 — Mining / Geology: ore-body slice model + bench contours
% A mining student models an ore body as a 3D block model with grades,
% renders isosurface-like slice stacks and bench contour maps.
clear; close all; clc;

% Block model 40x30x12, block = 5m x 5m x 10m
[X, Y, Zgrid] = meshgrid(0:5:195, 0:5:145, 0:10:110);

% Ellipsoidal ore body of grade %
cx = 100; cy = 70; cz = 55;
rx = 60; ry = 45; rz = 35;
G = 1.8 * exp(-(((X-cx)/rx).^2 + ((Y-cy)/ry).^2 + ((Zgrid-cz)/rz).^2));
G = G + 0.12*randn(size(G));          % grade noise
G = max(G, 0);

fprintf('mean grade  = %.2f %%\n', mean(G(:)));
fprintf('max grade   = %.2f %%\n', max(G(:)));
blocks = sum(G(:) > 0.5);
fprintf('ore blocks  = %d (vol = %.0f m^3)\n', blocks, blocks*5*5*10);

% Horizontal bench at z = 55 m
k = round(size(G,3)/2);               % bench index (mid-depth)
figure('Name','Bench 55m');
contourf(squeeze(X(1,:,1)), squeeze(Y(:,1,1)), squeeze(G(:,:,k)), 12);
xlabel('x [m]'); ylabel('y [m]');
title('Grade contours — mid bench');
colorbar; colormap(copper);
axis equal;

% Vertical section through y = 70 m (longitudinal profile)
j = round(size(G,2)/2);
figure('Name','Longitudinal section');
contourf(squeeze(X(1,j,:)), squeeze(Zgrid(1,1,:)), squeeze(G(:,j,:)), 12);
xlabel('x [m]'); ylabel('z [m]');
title('Grade section at mid y');
colorbar; colormap(copper);

% 3D scatter of high-grade blocks (block centroids above cutoff)
idx = find(G(:) > 0.6);
[xx, yy, zz] = ind2sub(size(G), idx);
figure('Name','High-grade blocks');
plot3(X(xx), Y(yy), Zgrid(zz)*1.0, '.', 'MarkerSize', 6);
xlabel('x [m]'); ylabel('y [m]'); zlabel('z [m]');
title('Blocks above 0.6% cutoff');
grid on; box on;

fprintf('done — 3 figures expected\n');
