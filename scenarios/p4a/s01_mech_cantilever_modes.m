%% s01 — Mechanical Engineering: vibration mode shapes of a cantilever
% A 3rd-year mech student runs the classic Euler-Bernoulli cantilever
% modal analysis for a lab report. Expected: smooth 3D surface of the
% first mode shape along the beam, camera default view, colorbar with
% z-displacement, title/labels, and a legend of the 3 mode curves in
% one 3D axes with hold.
clear; close all; clc;

E  = 70e9;          % aluminum [Pa]
b  = 0.02; h = 0.004; L = 0.3;   % cross-section + length [m]
I  = b*h^3/12;
rho = 2700;         % density
A  = b*h;
N  = 200;
x  = linspace(0, L, N);

% First 3 mode shapes of clamped-free beam (analytic)
betaL = [1.8751 4.6941 7.8547];
modes = zeros(N, 3);
for k = 1:3
    bl = betaL(k);
    modes(:,k) = cosh(x/L*bl) - cos(x/L*bl) ...
        - (cosh(bl)+cos(bl))/(sinh(bl)+sin(bl)) * (sinh(x/L*bl) - sin(x/L*bl));
    wn = (bl/L)^2 * sqrt(E*I/(rho*A));
    fprintf('Mode %d: f = %.1f Hz\n', k, wn/(2*pi));
end

figure('Name','Cantilever modes');
hold on;
for k = 1:3
    plot3(x*100, modes(:,k)*1000, k*ones(N,1), 'LineWidth', 1.4);
end
xlabel('x [cm]'); ylabel('w(x) [mm]'); zlabel('mode #');
title('First three cantilever mode shapes');
legend({'mode 1','mode 2','mode 3'});
grid on;

% Mode-1 mode-shape as a colored ribbon (surf on [x, y, w])
figure('Name','Mode-1 ribbon');
y = linspace(-b/2*100, b/2*100, 8);    % ribbon width in cm
[X, Y] = meshgrid(x*100, y);
W = repmat(modes(:,1)'*1000, 8, 1);    % mm — no y dependence
surf(X, Y, W);
xlabel('x [cm]'); ylabel('y [cm]'); zlabel('w [mm]');
title('Mode-1 displacement field');
colorbar; colormap(parula);
shading interp;

fprintf('done — 2 figures expected\n');
