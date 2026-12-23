<?php

namespace App\Desk;

use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\Routing\Attribute\Route;

final class ReturnController extends AbstractController
{
    #[Route('/returns', methods: 'GET')]
    public function index(): Response
    {
        return $this->renderForm('desk/returns.html.twig');
    }
}
