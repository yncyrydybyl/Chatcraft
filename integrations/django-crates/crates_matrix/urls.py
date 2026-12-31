from django.urls import path

from . import views

urlpatterns = [
    path('crates', views.export),
    path('changes', views.changes),
    path('photo/<int:pk>', views.photo),
    path('photo/for/<str:code>', views.add_photo),
]
